use crate::CliValue;

/// The frame a view's or light's transform is read in, before the shape
/// checks which frames its entity takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransformFrame {
    /// The document's frame.
    World,

    /// World axes centered on the subject's bounds.
    Subject,

    /// The view being rendered, so a light follows every view.
    Camera,

    /// One hierarchy node path's world transform, scale included, so a view
    /// or a light rides the node.
    Node,
}

impl CliValue for TransformFrame {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (TransformFrame::World, "world", "The document's frame"),
        (
            TransformFrame::Subject,
            "subject",
            "World axes centered on the subject's bounds",
        ),
        (
            TransformFrame::Camera,
            "camera",
            "The view being rendered, so a light follows every view",
        ),
        (
            TransformFrame::Node,
            "node",
            "The node path a --view-node or --light-node gives, scale included",
        ),
    ];
}
