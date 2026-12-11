use crate::{
    Dependencies, MeshOutput, MeshProcessed, MeshTask, OutputMode, Result, TaskFileHead,
    parent_dir, relative, with_suffix,
};
use std::path::{Path, PathBuf};

/// The number of columns in a multi-thumbnail grid: the four cardinal views lay
/// out two-by-two.
const GRID_COLUMNS: u32 = 2;

/// How much of the terminal's shorter side a multi-thumbnail grid spans, in
/// percent. 100 fills the shorter side exactly; this leaves a small margin for
/// the prompt while still using most of the screen.
const GRID_SIDE_PERCENT: u32 = 90;

/// Downloads a terminal task's files (when it succeeded), rewrites its task file
/// at `json_path` with the final output, and reports the outcome. The recorded
/// output of a failed task still captures the raw response, with its
/// `task_error`.
pub fn finish_task(
    dependencies: &impl Dependencies,
    task: MeshTask,
    head: &TaskFileHead,
    json_path: &Path,
    output_base_abs: &Path,
    output: OutputMode,
) -> Result<()> {
    let json_dir = parent_dir(json_path);
    let succeeded = task.status == "SUCCEEDED";
    let processed = if succeeded {
        download_outputs(dependencies, &task, output_base_abs, &json_dir)?
    } else {
        MeshProcessed::default()
    };
    // The downloaded thumbnails' absolute paths, front first, recovered from
    // their task-file-relative paths before `processed` is consumed below.
    let thumbnails: Vec<PathBuf> = processed
        .thumbnail_files
        .iter()
        .map(|(_, rel)| json_dir.join(rel))
        .collect();
    let done = MeshOutput::Done {
        raw_json: task.raw_json,
        processed,
    };
    dependencies.write_task_file(json_path, head, &done)?;
    if !succeeded {
        // A terminal non-success is the API's outcome to report, not a misuse of
        // this program, so print it and exit cleanly rather than erroring out.
        if let Some(line) = output.failure_line(
            &head.task_id,
            &task.status,
            task.progress,
            task.error_message.as_deref(),
        ) {
            dependencies.write_stdout(line.as_bytes())?;
        }
        return Ok(());
    }
    if let Some(line) = output.report_line(&head.task_id, &task.status, task.progress) {
        dependencies.write_stdout(line.as_bytes())?;
    }
    // viuer leaves the cursor directly below an image without a trailing
    // newline, so each render emits one to end on a fresh line.
    match output.select_thumbnails(&thumbnails) {
        [] => {}

        [single] => {
            dependencies.display_image_in_terminal(single)?;
            dependencies.write_stdout(b"\n")?;
        }

        many => {
            let paths: Vec<&Path> = many.iter().map(PathBuf::as_path).collect();
            dependencies.display_images_in_grid(&paths, GRID_COLUMNS, GRID_SIDE_PERCENT)?;
            dependencies.write_stdout(b"\n")?;
        }
    }
    Ok(())
}

/// Downloads a completed task's files into the task file's directory and records
/// their paths, relative to the task file.
fn download_outputs(
    dependencies: &impl Dependencies,
    task: &MeshTask,
    output_base_abs: &Path,
    json_dir: &Path,
) -> Result<MeshProcessed> {
    let mut processed = MeshProcessed::default();

    for (format, url) in &task.model_urls {
        let suffix = if format == "pre_remeshed_glb" {
            ".pre-remeshed.glb".to_owned()
        } else {
            format!(".{format}")
        };
        let path = write_download(dependencies, url, output_base_abs, &suffix)?;
        processed
            .model_files
            .push((format.clone(), relative(json_dir, &path)));
    }

    for (map, url) in &task.texture_urls {
        // Meshy's base color map is recorded as `albedo`.
        let name = if map == "base_color" { "albedo" } else { map };
        let path = write_download(dependencies, url, output_base_abs, &format!(".{name}.png"))?;
        processed
            .texture_files
            .push((name.to_owned(), relative(json_dir, &path)));
    }

    for (name, url) in &task.thumbnail_urls {
        let path = write_download(
            dependencies,
            url,
            output_base_abs,
            &format!(".thumbnail-{name}.png"),
        )?;
        processed
            .thumbnail_files
            .push((name.clone(), relative(json_dir, &path)));
    }

    Ok(processed)
}

/// Downloads a URL and writes it to `<output-base><suffix>`, returning the path.
fn write_download(
    dependencies: &impl Dependencies,
    url: &str,
    output_base_abs: &Path,
    suffix: &str,
) -> Result<PathBuf> {
    let path = with_suffix(output_base_abs, suffix);
    let bytes = dependencies.download(url)?;
    dependencies.write_file(&path, &bytes)?;
    Ok(path)
}
