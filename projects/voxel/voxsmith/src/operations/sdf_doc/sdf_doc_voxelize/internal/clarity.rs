/// How much light a material's surface lets through, which decides the cells
/// surface fill keeps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clarity {
    /// Blocks all light, and no palette track drives it.
    Opaque,

    /// Blocks all light at rest, while a palette track can let some through.
    Driven,

    /// Lets some light through at rest.
    SeeThrough,
}
