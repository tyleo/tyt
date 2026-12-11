use crate::MeshProcessed;

/// The `payload.output` of a task file: `"pending"` until the task completes,
/// then the completed output.
#[derive(Clone, Debug)]
pub enum MeshOutput {
    /// The task has not completed; serialized as the string `"pending"`.
    Pending,

    /// The task completed and its result files were written.
    Done {
        /// The verbatim Meshy task object, stored as `output.raw`.
        raw_json: Vec<u8>,

        /// The local files written from the task, stored as `output.processed`.
        processed: MeshProcessed,
    },
}
