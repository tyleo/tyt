use crate::{
    Error, Result,
    operations::object::{CheckedDestination, MeshElement},
};
use vox_value_language::{CheckedProgram, EvaluatedProgram, Value, eval_expression};

/// A checked record evaluated over one geometry.
pub struct ProgramRun<'a> {
    pub checked: &'a CheckedProgram,

    pub evaluated: EvaluatedProgram,

    pub destinations: &'a [CheckedDestination],
}

impl ProgramRun<'_> {
    /// The checked destination at `element`.
    pub(crate) fn destination(&self, element: &MeshElement) -> &CheckedDestination {
        self.destinations
            .iter()
            .find(|checked| checked.destination.element == *element)
            .expect("every value the record writes is a destination")
    }

    /// The value `checked` evaluates to. An error rises from its element.
    pub(crate) fn value(&self, checked: &CheckedDestination) -> Result<Value> {
        eval_expression(&checked.expression, &self.evaluated)
            .map_err(|error| Error::mesh_record(checked.destination.element.clone(), error))
    }
}
