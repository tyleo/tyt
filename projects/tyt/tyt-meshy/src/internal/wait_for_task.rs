use crate::{Dependencies, Error, MeshTask, OutputMode, Result, TaskFileHead, is_terminal};

/// Polls the task `head` names until it reaches a terminal status or the
/// timeout elapses. Each non-terminal poll reports the task's current progress
/// through `output` (silent for the `id` and `quiet` modes).
pub fn wait_for_task(
    dependencies: &impl Dependencies,
    api_key: &str,
    head: &TaskFileHead,
    output: OutputMode,
    interval: u64,
    timeout: u64,
) -> Result<MeshTask> {
    let mut waited = 0u64;
    loop {
        let task = dependencies.get_task(api_key, head.task_kind, &head.task_id)?;
        if is_terminal(&task) {
            return Ok(task);
        }
        if let Some(line) = output.poll_line(&head.task_id, &task.status, task.progress) {
            dependencies.write_stdout(line.as_bytes())?;
        }
        if waited >= timeout {
            return Err(Error::PollTimeout(timeout));
        }
        dependencies.sleep(interval)?;
        waited += interval;
    }
}
