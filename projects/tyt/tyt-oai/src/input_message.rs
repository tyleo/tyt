use crate::Role;
use std::path::PathBuf;

/// A single message in a request to the model.
///
/// When `image` is set the message is sent as a multi-part user turn, with
/// `image_first` controlling the order of its text and image; otherwise it is a
/// plain text turn.
#[derive(Clone, Debug)]
pub struct InputMessage {
    /// Who authored the message.
    pub role: Role,

    /// The text content.
    pub text: String,

    /// A prior image to attach, referenced by file path, if any.
    pub image: Option<PathBuf>,

    /// When `image` is present, whether it precedes the text.
    pub image_first: bool,
}

impl InputMessage {
    /// Creates a text-only message authored by `role`.
    pub fn text(role: Role, text: impl Into<String>) -> Self {
        InputMessage {
            role,
            text: text.into(),
            image: None,
            image_first: false,
        }
    }

    /// Creates a user message bundling an image with text.
    pub fn user_image(image: PathBuf, text: String, image_first: bool) -> Self {
        InputMessage {
            role: Role::User,
            text,
            image: Some(image),
            image_first,
        }
    }
}
