use crate::TaskKind;

/// The fixed parts of a `*.meshy.{mesh,texture}.json` task file: enough to poll
/// the task and write the file, preserving its `payload.input`.
#[derive(Clone, Debug)]
pub struct TaskFileHead {
    /// The Meshy task id.
    pub task_id: String,

    /// The task kind, selecting the API and written as `taskKind`.
    pub task_kind: TaskKind,

    /// The verbatim `payload.input` object, as JSON bytes.
    pub input_json: Vec<u8>,
}
