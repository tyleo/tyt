/// What a finished program wrote and how it exited.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgramOutput {
    /// The exit code, or `None` when a signal ended the program.
    pub code: Option<i32>,

    /// Everything the program wrote to standard output.
    pub stdout: Vec<u8>,

    /// Everything the program wrote to standard error.
    pub stderr: Vec<u8>,
}

impl ProgramOutput {
    /// Whether the program exited with code 0.
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }
}
