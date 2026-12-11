use crate::{
    Dependencies, MeshOutput, OutputMode, Result, TaskFileHead, WaitArgs, finish_task,
    wait_for_task,
};
use std::path::Path;

/// Records a freshly created task as pending at `json_path` and reports it.
/// With `--wait`, then blocks until the task finishes and records its output.
pub fn track_task(
    dependencies: &impl Dependencies,
    api_key: &str,
    head: &TaskFileHead,
    json_path: &Path,
    output_base_abs: &Path,
    output: OutputMode,
    wait: &WaitArgs,
) -> Result<()> {
    // Record the task before any wait so its id is never lost on a later
    // failure.
    dependencies.write_task_file(json_path, head, &MeshOutput::Pending)?;
    // The id is known up front, so print it once; the status lines that
    // follow need not repeat it.
    if let Some(line) = output.id_line(&head.task_id) {
        dependencies.write_stdout(line.as_bytes())?;
    }
    let Some((interval, timeout)) = wait.interval_timeout() else {
        // Not waiting: report the freshly created, still-pending task.
        if let Some(line) = output.report_line(&head.task_id, "PENDING", 0) {
            dependencies.write_stdout(line.as_bytes())?;
        }
        return Ok(());
    };

    let task = wait_for_task(dependencies, api_key, head, output, interval, timeout)?;
    finish_task(dependencies, task, head, json_path, output_base_abs, output)
}
