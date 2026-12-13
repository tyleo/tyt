use clap::{Arg, Command};

/// Whether `a` and `b`, options of `command`, exclude each other.
pub fn args_exclude(command: &Command, a: &Arg, b: &Arg) -> bool {
    let conflicts = |arg: &Arg, other: &Arg| {
        (command.get_arg_conflicts_with(arg).iter())
            .any(|conflict| conflict.get_id() == other.get_id())
    };

    conflicts(a, b) || conflicts(b, a)
}
