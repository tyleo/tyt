use crate::ArmOptions;

/// The arms [`setup_round`](crate::setup_round()) gives the slots. Slot 1 of
/// each prompt runs arm 1, and its `-2` slot runs arm 2.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupOptions {
    /// Arm 1, then arm 2.
    pub arms: [ArmOptions; 2],
}
