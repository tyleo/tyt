use crate::{
    REVIEW_VIEWS, Result, RoundDirs, crop_tile, dependencies::Dependencies, harness_dir,
    load_prompts, read_json, run_checked, trial_error, trials_root,
};
use serde_json::{Value, json};
use std::{ffi::OsString, path::Path};

/// The edge of a tile in pixels.
const SIZE: usize = 900;

/// The widest strip WebP holds.
const MAX_STRIP: usize = 16383;

/// The font of a blank tile's label.
const FONT: &str = "/System/Library/Fonts/Supplemental/Arial.ttf";

/// Builds a page for ranking a judged round's models by eye, one large image
/// at a time.
pub fn build_viewer(dependencies: &impl Dependencies, round: Option<&str>) -> Result<()> {
    let deps = dependencies;
    let dirs = RoundDirs {
        root: trials_root(deps)?,
        round: round.map(String::from),
    };
    let here = harness_dir(deps)?;
    let runs_dir = dirs.runs_dir();
    let viewer = dirs.base().join("viewer");
    let prompts = load_prompts(deps, &here)?;

    deps.remove_all(&viewer)?;
    deps.create_dir_all(&viewer.join("img"))?;

    let scratch = deps.create_temp_dir()?;
    let mut data = Vec::new();

    for prompt in &prompts {
        let folder = runs_dir.join(&prompt.dir).join("judge");
        let order_path = runs_dir.join(&prompt.dir).join("judge-order.json");

        if deps.stat(&order_path)?.is_none() {
            return Err(trial_error(format!(
                "{} has no judge-order.json; judge the round first",
                prompt.dir
            )));
        }

        let mut labels: Vec<String> = match read_json(deps, &order_path)? {
            Value::Object(order) => order.keys().cloned().collect(),

            _ => {
                return Err(trial_error(format!(
                    "{} maps no labels",
                    order_path.display()
                )));
            }
        };
        labels.sort();

        let exists =
            |name: String| -> Result<bool> { Ok(deps.stat(&folder.join(name))?.is_some()) };
        let mut sheets = 1;

        for label in &labels {
            for n in 1..100 {
                if exists(format!("{label}-sheet-{n}.png"))? {
                    sheets = sheets.max(n);
                }
            }
        }

        let mut shots = Vec::new();

        for (k, shot) in prompt.shots.iter().enumerate() {
            let k = k + 1;
            let mut any = false;

            for label in &labels {
                any |= exists(format!("{label}-shot-{k}.png"))?;
            }

            if any {
                shots.push((k, shot));
            }
        }

        let mut views: Vec<String> = (1..=sheets)
            .flat_map(|n| {
                REVIEW_VIEWS.iter().map(move |view| {
                    if sheets == 1 {
                        view.to_string()
                    } else {
                        format!("{view} {n}")
                    }
                })
            })
            .collect();
        views.extend(shots.iter().map(|(k, shot)| format!("shot {k}: {shot}")));

        if views.len() * SIZE > MAX_STRIP {
            return Err(trial_error(format!(
                "{} has {} views, too many for one strip",
                prompt.dir,
                views.len()
            )));
        }

        for label in &labels {
            let mut tiles = Vec::new();

            for n in 1..=sheets {
                let sheet = folder.join(format!("{label}-sheet-{n}.png"));

                for index in 0..REVIEW_VIEWS.len() {
                    let tile = scratch.path().join(format!("{}.png", tiles.len()));

                    if deps.stat(&sheet)?.is_some() {
                        crop_tile(deps, &sheet, index, &args(["-resize", &resize()], &tile))?;
                    } else {
                        let text = if n == 1 {
                            "no model".into()
                        } else {
                            format!("no model {n}")
                        };
                        blank(deps, &tile, &text)?;
                    }

                    tiles.push(tile);
                }
            }

            for (k, _) in &shots {
                let shot = folder.join(format!("{label}-shot-{k}.png"));
                let tile = scratch.path().join(format!("{}.png", tiles.len()));

                if deps.stat(&shot)?.is_some() {
                    let mut resize_args = vec![OsString::from(&shot)];
                    resize_args.extend(args(["-resize", &resize()], &tile));
                    run_checked(deps, Path::new("magick"), &resize_args)?;
                } else {
                    blank(deps, &tile, "not modeled")?;
                }

                tiles.push(tile);
            }

            let mut strip: Vec<OsString> = tiles.into_iter().map(OsString::from).collect();
            strip.extend(args(
                ["+append", "-quality", "80"],
                &viewer
                    .join("img")
                    .join(format!("{}-{label}.webp", prompt.dir)),
            ));
            run_checked(deps, Path::new("magick"), &strip)?;
        }

        deps.write_stdout(
            format!(
                "{}: {} models, {} views\n",
                prompt.dir,
                labels.len(),
                views.len()
            )
            .as_bytes(),
        )?;
        data.push(json!({
            "dir": prompt.dir,
            "prompt": prompt.prompt,
            "labels": labels,
            "views": views,
        }));
    }

    let page = String::from_utf8_lossy(&deps.read_file(&here.join("viewer.html"))?).into_owned();
    let index = viewer.join("index.html");
    deps.write_file(
        &index,
        page.replace("/*DATA*/[]", &Value::Array(data).to_string())
            .as_bytes(),
    )?;
    Ok(deps.write_stdout(format!("{}\n", index.display()).as_bytes())?)
}

/// The `-resize` geometry of a tile.
fn resize() -> String {
    format!("{SIZE}x{SIZE}")
}

/// `words` then `path` as program arguments.
fn args<const N: usize>(words: [&str; N], path: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = words.into_iter().map(OsString::from).collect();
    args.push(path.into());
    args
}

/// Writes a blank tile labeled `text` to `path`.
fn blank(dependencies: &impl Dependencies, path: &Path, text: &str) -> Result<()> {
    let mut words: Vec<OsString> = [
        "-size",
        &resize(),
        "xc:#1b1b1b",
        "-fill",
        "#8a8a8a",
        "-gravity",
        "center",
        "-font",
        FONT,
        "-pointsize",
        "48",
        "-annotate",
        "+0+0",
        text,
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    words.push(path.into());
    run_checked(dependencies, Path::new("magick"), &words)?;

    Ok(())
}
