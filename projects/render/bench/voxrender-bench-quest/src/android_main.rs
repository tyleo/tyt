use crate::{
    Error, Result, XrApp, XrGpu, XrSystem, launch_args, probe_gpu, probe_indirect, probe_pipelines,
    probe_system,
};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use android_logger::Config;
use clap::error::ErrorKind;
use log::LevelFilter;
use std::{panic, time::Duration};
use voxrender_bench::cli::{QuestCommand, QuestLine};
use voxrender_bench_config::BenchConfig;

/// How long the loop sleeps on Android's events while no session runs.
const IDLE_POLL: Duration = Duration::from_millis(100);

/// The entry point android-activity calls on its main loop thread. The
/// activity finishes when it returns.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        Config::default()
            .with_max_level(LevelFilter::Info)
            .with_tag("voxrender-bench"),
    );

    // Without this hook, a panic that android-activity catches reaches no log.
    panic::set_hook(Box::new(|info| log::error!("{info}")));

    if let Err(error) = run(&app) {
        log::error!("{error}");
    }
}

fn run(app: &AndroidApp) -> Result<()> {
    let files = app.external_data_path().ok_or(Error::NoFiles)?;
    let config = BenchConfig::load_dir(&files).map_err(Error::Config)?;
    let text = launch_args(app)?.unwrap_or_default();

    log::info!("line: {text}");

    let line = match QuestLine::read(&config, &text) {
        Ok(read) => read,

        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            for line in error.render().to_string().lines() {
                log::info!("{line}");
            }

            return Ok(());
        }

        Err(error) => return Err(Error::Line(error.render().to_string())),
    };

    // A line's stands read before the session opens, so a bad stand ends
    // the run at once.
    let places = match &line.command {
        QuestCommand::Gallery(gallery) => {
            Some(gallery.places.places(&config).map_err(Error::Bench)?)
        }
        QuestCommand::Scene(_) => None,
    };

    let android_sdk_version =
        u32::try_from(AndroidApp::sdk_version()).expect("Android API levels are positive");

    let xr = XrSystem::new(app)?;

    probe_system(&xr)?;

    let gpu = XrGpu::new(&xr, android_sdk_version, &files)?;

    probe_gpu(&gpu)?;
    probe_indirect(&gpu.gpu)?;

    let statistics = match &line.command {
        QuestCommand::Gallery(gallery) => gallery.statistics,
        QuestCommand::Scene(scene) => scene.statistics,
    };

    if statistics {
        probe_pipelines(&gpu)?;
    }

    let mut xr_app = XrApp::new(xr, gpu, &line.command, places, &files)?;

    let mut destroyed = false;

    while !destroyed {
        let timeout = if xr_app.running() {
            Duration::ZERO
        } else {
            IDLE_POLL
        };

        app.poll_events(Some(timeout), |event| {
            if let PollEvent::Main(MainEvent::Destroy) = event {
                destroyed = true;
            }
        });

        take_input(app);

        if !xr_app.poll()? {
            break;
        }

        if xr_app.running() {
            xr_app.frame()?;
        }
    }

    Ok(())
}

/// Answers every input event Android holds for the activity. Android stops
/// an activity that leaves a key unanswered for five seconds. OpenXR carries
/// the controllers. A button Android gets back unhandled can fall back to
/// the key that finishes the activity.
fn take_input(app: &AndroidApp) {
    let mut events = app
        .input_events_iter()
        .expect("the loop holds no other iterator of the events");

    while events.next(|_| InputStatus::Handled) {}
}
