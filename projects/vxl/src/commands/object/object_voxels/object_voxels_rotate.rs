use crate::{Dependencies, ObjectEdit, Result, cli_value_parser};
use clap::Parser;
use ty_math::TyAxis3;
use voxsmith::operations::object::{QuarterTurns, rotate_object_voxels};

/// Turns objects' voxels about the grid's center in quarter turns that follow
/// the right-hand rule. One or three turns need the two turned dimensions to be
/// equal. `node set rotation` turns any object.
#[derive(Clone, Debug, Parser)]
#[command(name = "rotate")]
pub struct ObjectVoxelsRotate {
    #[command(flatten)]
    objects: ObjectEdit,

    /// The grid axis to turn about.
    #[arg(value_name = "axis", long, value_parser = cli_value_parser::<TyAxis3>())]
    axis: TyAxis3,

    /// How many quarter turns to make.
    #[arg(value_name = "turns", long, value_parser = cli_value_parser::<QuarterTurns>())]
    turns: QuarterTurns,
}

impl ObjectVoxelsRotate {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.objects.edit(&dependencies, |main, object_ids| {
            Ok(rotate_object_voxels(
                main, object_ids, self.axis, self.turns,
            )?)
        })
    }
}
