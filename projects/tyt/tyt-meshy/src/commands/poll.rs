use crate::{Dependencies, OutputMode, Result, WaitArgs, finish_task, is_terminal, wait_for_task};
use clap::Parser;
use std::path::{Path, PathBuf};

/// Polls a previously created Meshy task and, once it has completed, writes its result files.
///
/// Reads a `<output-base>.meshy.mesh.json` or `<output-base>.meshy.texture.json`
/// written by `mesh` or `texture`, polls the task named by
/// its `taskId` (using its `taskKind` to select the API), and on completion
/// rewrites the file in place with the final `output` and downloads the result
/// files alongside it.
#[derive(Clone, Debug, Parser)]
#[command(name = "poll")]
pub struct Poll {
    /// The input `<output-base>.meshy.mesh.json` or
    /// `<output-base>.meshy.texture.json` file, relative to the current
    /// directory.
    #[arg(value_name = "meshy-json")]
    meshy_json_path: PathBuf,

    /// How much to print.
    #[arg(value_name = "output", long, value_enum, default_value_t = OutputMode::AllThumbnails)]
    output: OutputMode,

    #[command(flatten)]
    wait: WaitArgs,
}

impl Poll {
    /// Checks the task and rewrites its task file once the task finishes.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let Poll {
            meshy_json_path,
            output,
            wait,
        } = self;

        // The tracking file is rewritten in place; outputs are named from its
        // base (the path with its `.meshy.{mesh,texture}.json` suffix stripped)
        // and written alongside it.
        let cwd = dependencies.current_dir()?;
        let json_path = cwd.join(meshy_json_path);
        let output_base_abs = strip_suffix(&json_path);

        let head = dependencies.read_task_file(&json_path)?;
        let api_key = dependencies.meshy_api_key()?;

        // The id is known up front, so print it once; the status lines that
        // follow need not repeat it.
        if let Some(line) = output.id_line(&head.task_id) {
            dependencies.write_stdout(line.as_bytes())?;
        }

        let task = match wait.interval_timeout() {
            Some((interval, timeout)) => {
                wait_for_task(&dependencies, &api_key, &head, output, interval, timeout)?
            }

            None => {
                // Check once: report and stop when still in progress.
                let task = dependencies.get_task(&api_key, head.task_kind, &head.task_id)?;
                if !is_terminal(&task) {
                    if let Some(line) =
                        output.report_line(&head.task_id, &task.status, task.progress)
                    {
                        dependencies.write_stdout(line.as_bytes())?;
                    }
                    return Ok(());
                }
                task
            }
        };

        finish_task(
            &dependencies,
            task,
            &head,
            &json_path,
            &output_base_abs,
            output,
        )
    }
}

/// Strips a trailing `.meshy.mesh.json` or `.meshy.texture.json` from `path`,
/// falling back to dropping a single extension when neither suffix is present.
fn strip_suffix(path: &Path) -> PathBuf {
    if let Some(text) = path.to_str() {
        for suffix in [".meshy.mesh.json", ".meshy.texture.json"] {
            if let Some(stripped) = text.strip_suffix(suffix) {
                return PathBuf::from(stripped);
            }
        }
    }
    path.with_extension("")
}
