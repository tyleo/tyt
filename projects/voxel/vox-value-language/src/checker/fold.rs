/// How `any` and `all` fold a bool's components into one.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Fold {
    All,

    Any,
}
