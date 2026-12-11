use crate::{
    ContinueKind, Conv, Dependencies, Error, InputMessage, OaiRequest, Quality, Result, Role, Turn,
};
use clap::{ArgAction, Parser};
use std::path::{Path, PathBuf};
use tyt_common::relativize;

/// The default model used to generate images, when `--model` is not given. Any
/// model supporting the `image_generation` tool works; `gpt-image-1` produces
/// the image itself.
const MODEL: &str = "gpt-5.1";

/// The label prefixing each prior image when reconstructing a conversation so
/// the model recognizes them as its own earlier outputs.
const IMAGE_LABEL: &str = "Your image from the previous conversation:";

/// The canonical file name of the OpenAI image conversation file. It is the
/// default when `--oai-img-file` is omitted, and the name looked up inside a
/// directory passed to `--oai-img-file`.
const CONV_FILE_NAME: &str = "oai.img.json";

/// Generates images from conversations using the OpenAI API.
///
/// Reads or creates an `oai.img.json` file and, by default, continues the most
/// recent conversation in place via its last `previous_response_id`. If that
/// response is no longer cached by OpenAI, the run fails and asks you to re-run
/// with a `--continue-kind` reconstruction mode that rebuilds context locally.
#[derive(Clone, Debug, Parser)]
#[command(name = "img")]
pub struct Img {
    /// The next user message in the conversation. When omitted, it is read
    /// from stdin (e.g. `cat prompt.md | tyt oai img`).
    #[arg(value_name = "message")]
    message: Option<String>,

    /// Path to the OpenAI image conversation file to use, or a directory
    /// containing it under the name `oai.img.json`.
    #[arg(value_name = "oai-img-file", long = "oai-img-file")]
    conv: Option<PathBuf>,

    /// The model used to generate images. Any model supporting the
    /// `image_generation` tool works.
    #[arg(value_name = "model", long, default_value_t = MODEL.to_owned())]
    model: String,

    /// An image to send with the message, relative to the current directory.
    /// It is stored in the conversation relative to the OpenAI image
    /// conversation file.
    #[arg(value_name = "input-image", long = "input-image")]
    input_image: Option<PathBuf>,

    /// A system prompt file to prepend, resolved from the configured
    /// `oai.img.systemPromptsDir`. Repeatable; the prompts are prepended in the
    /// order given.
    #[arg(value_name = "system-prompt", long = "system-prompt")]
    system_prompt: Vec<String>,

    /// Responds conversationally without generating an image.
    #[arg(
        value_name = "no-gen",
        long = "no-gen",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_value_t = false,
        default_missing_value = "true",
    )]
    no_gen: bool,

    /// How to continue the conversation.
    #[arg(
        value_name = "continue-kind",
        long = "continue-kind",
        value_enum,
        default_value_t = ContinueKind::PreviousResponseId,
    )]
    continue_kind: ContinueKind,

    /// The rendering quality of the generated image.
    #[arg(
        value_name = "quality",
        long,
        value_enum,
        default_value_t = Quality::Auto,
    )]
    quality: Quality,
}

impl Img {
    /// Sends the message and records the exchange in the OpenAI image
    /// conversation file.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let message = match self.message {
            Some(message) => message,
            None => dependencies.read_stdin()?,
        };
        let message = message.trim_end().to_owned();
        if message.is_empty() {
            return Err(Error::NoMessage);
        }

        let system_prompts = load_system_prompts(&dependencies, &self.system_prompt)?;

        // Anchor the conversation directory absolutely so its images resolve to
        // the same files regardless of the current working directory.
        let cwd = dependencies.current_dir()?;
        let conv_arg = cwd.join(self.conv.unwrap_or_else(|| PathBuf::from(CONV_FILE_NAME)));
        // The argument may name the OpenAI image conversation file itself or a
        // directory holding it under the canonical `oai.img.json` name.
        let conv_path = if dependencies.is_dir(&conv_arg)? {
            conv_arg.join(CONV_FILE_NAME)
        } else {
            conv_arg
        };
        let conv_dir = conversation_dir(&conv_path);

        // The input image is given relative to the cwd but stored relative to the
        // conv file so it travels with the conversation.
        let input_image = self.input_image.map(|path| {
            relativize(&conv_dir, &cwd.join(path))
                .to_string_lossy()
                .into_owned()
        });

        let api_key = dependencies.oai_api_key()?;

        let mut conv = dependencies.read_conv(&conv_path)?.unwrap_or_default();

        let Plan {
            previous_response_id,
            input,
            new_conversation,
            user_image,
        } = build_request(
            &conv,
            &conv_dir,
            self.continue_kind,
            &message,
            input_image,
            &system_prompts,
        )?;
        let request = OaiRequest {
            model: self.model,
            previous_response_id,
            input,
            generate_image: !self.no_gen,
            quality: self.quality,
        };

        let response = dependencies.generate_image(&api_key, &request)?;

        // Only mutate oai.img.json after a successful response so a failed run
        // leaves the file untouched and can be retried safely.
        let image_file = match &response.image_png {
            Some(bytes) => {
                let file_name = format!("{}.png", conv.next_image_id);
                dependencies.write_image(&conv_dir.join(&file_name), bytes)?;
                conv.next_image_id += 1;
                Some(file_name)
            }

            None => None,
        };

        let user_turn = Turn {
            role: Role::User,
            content: message,
            // `--input-image`, or the image an image-only reconstruction feeds
            // back, is recorded on the user turn (relative to the conv file).
            image: user_image,
            revised_prompt: None,
            response_id: None,
        };
        let assistant_turn = Turn {
            role: Role::Assistant,
            content: response.text.clone(),
            // The revised prompt only pertains to a generated image, so it is
            // dropped on a text-only (`--no-gen`) turn.
            revised_prompt: image_file.as_ref().and(response.revised_prompt),
            image: image_file.clone(),
            response_id: Some(response.response_id),
        };

        // A new conversation opens with its prefix (system turns plus the prior
        // context the request replayed); continuing in place just appends.
        if let Some(prefix) = new_conversation {
            conv.conversations.push(prefix);
        }
        conv.conversations
            .last_mut()
            .expect("the last conversation was continued in place or just pushed")
            .extend([user_turn, assistant_turn]);

        dependencies.write_conv(&conv_path, &conv)?;

        if !response.text.is_empty() {
            dependencies.write_stdout(response.text.as_bytes())?;
            dependencies.write_stdout(b"\n")?;
        }

        if let Some(file_name) = &image_file {
            dependencies.display_image_in_terminal(&conv_dir.join(file_name))?;
            // viuer leaves the cursor directly below the image without a
            // trailing newline, so emit one to end on a fresh line.
            dependencies.write_stdout(b"\n")?;
        }

        Ok(())
    }
}

/// The request input to send and how it is recorded in `oai.img.json`.
struct Plan {
    /// The response to continue from, when continuing in place.
    previous_response_id: Option<String>,

    /// The messages making up the request input.
    input: Vec<InputMessage>,

    /// The turns opening a new conversation ahead of the new user turn: the
    /// effective system turns followed by the prior context the request
    /// replayed. `None` when continuing the last conversation in place.
    new_conversation: Option<Vec<Turn>>,

    /// The prior image an image-only reconstruction feeds back alongside the new
    /// user message, recorded on the new user turn, if any.
    user_image: Option<String>,
}

/// Returns the directory holding the OpenAI image conversation file and its
/// images.
fn conversation_dir(conv_path: &Path) -> PathBuf {
    match conv_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// Builds the new user message, attaching `image` (a path relative to the
/// conversation directory) ahead of the text when one is present.
fn new_user_message(conv_dir: &Path, message: &str, image: &Option<String>) -> InputMessage {
    match image {
        Some(file) => InputMessage::user_image(conv_dir.join(file), message.to_owned(), true),
        None => InputMessage::text(Role::User, message),
    }
}

/// Resolves each requested `--system-prompt` file against the configured
/// `oai.img.systemPromptsDir` and reads its contents, preserving order.
fn load_system_prompts(dependencies: &impl Dependencies, names: &[String]) -> Result<Vec<String>> {
    if names.is_empty() {
        return Ok(Vec::new());
    }

    let dir = dependencies.system_prompts_dir()?;

    names
        .iter()
        .map(|name| dependencies.read_system_prompt(&dir.join(name)))
        .collect()
}

/// Builds the API request and how `oai.img.json` records its turns.
///
/// Stored system prompts carry over across reconstructions unless
/// `--system-prompt` replaces them or the mode is `new-conversation`.
fn build_request(
    conv: &Conv,
    conv_dir: &Path,
    continue_kind: ContinueKind,
    message: &str,
    input_image: Option<String>,
    flag_prompts: &[String],
) -> Result<Plan> {
    // A missing last conversation has nothing to continue or carry over, just
    // like an empty one.
    let last = conv
        .conversations
        .last()
        .map(Vec::as_slice)
        .unwrap_or_default();

    // Continuing in place is the one case that does not rebuild context: the
    // server retains it. Passing --system-prompt here is a mistake, since those
    // prompts are already applied and cannot be changed without rebuilding.
    if let (ContinueKind::PreviousResponseId, Some(previous_response_id)) =
        (continue_kind, last_response_id(last))
    {
        if !flag_prompts.is_empty() {
            return Err(Error::SystemPromptOnContinuation);
        }
        return Ok(Plan {
            previous_response_id: Some(previous_response_id),
            input: vec![new_user_message(conv_dir, message, &input_image)],
            new_conversation: None,
            user_image: input_image,
        });
    }

    // last-image-only sends only the conversation's own last image, so it would
    // shadow an explicit --input-image; the combination is rejected.
    if input_image.is_some() && matches!(continue_kind, ContinueKind::LastImageOnly) {
        return Err(Error::InputImageWithLastImageOnly);
    }

    let system_prompts: Vec<String> = if !flag_prompts.is_empty() {
        flag_prompts.to_vec()
    } else if matches!(continue_kind, ContinueKind::NewConversation) {
        // A new conversation deliberately starts fresh, inheriting nothing.
        Vec::new()
    } else {
        stored_system_prompts(last)
    };

    // Otherwise a new conversation is built from the replayed context. The same
    // turns drive both the request and what is stored, so oai.img.json records
    // exactly what the model received.
    let (carried, context_image) = context_turns(continue_kind, last)?;
    // An explicit --input-image overrides the image a reconstruction would
    // otherwise feed back on the new user turn.
    let user_image = input_image.or(context_image);

    // System prompts open the conversation so they steer the model from the
    // start, in the order given.
    let mut prefix: Vec<Turn> = system_prompts
        .into_iter()
        .map(|content| Turn {
            role: Role::System,
            content,
            image: None,
            revised_prompt: None,
            response_id: None,
        })
        .collect();
    prefix.extend(carried);

    let mut input = context_to_input(&prefix, conv_dir);
    input.push(new_user_message(conv_dir, message, &user_image));

    Ok(Plan {
        previous_response_id: None,
        input,
        new_conversation: Some(prefix),
        user_image,
    })
}

/// Returns the prior-conversation turns a reconstruction `--continue-kind`
/// re-sends, plus an image fed back on the new user turn in image-only mode.
/// The last-image modes fail with [`Error::NoLastImage`] when the conversation
/// has no image to continue from.
///
/// Each generated image carried forward gets an [`image_blob`] turn. Existing
/// blobs pass through unchanged so repeated reconstructions neither duplicate
/// nor relabel them.
fn context_turns(
    continue_kind: ContinueKind,
    conversation: &[Turn],
) -> Result<(Vec<Turn>, Option<String>)> {
    let non_system = || conversation.iter().filter(|turn| turn.role != Role::System);
    let final_image = || final_image_file(conversation).ok_or(Error::NoLastImage);

    match continue_kind {
        // No prior context is replayed: previous-response-id leaves it with the
        // server, and new-conversation deliberately starts fresh.
        ContinueKind::PreviousResponseId | ContinueKind::NewConversation => Ok((Vec::new(), None)),

        // Every prior turn is re-sent: text as-is, each generated image as a
        // blob after the assistant turn that produced it; existing blobs and
        // other image-bearing user turns carry over unchanged.
        ContinueKind::AllImagesAllText => {
            let mut turns = Vec::new();
            for turn in non_system() {
                match &turn.image {
                    Some(file) if turn.role == Role::Assistant => {
                        turns.push(text_turn(turn));
                        turns.push(image_blob(file));
                    }

                    _ => turns.push(turn.clone()),
                }
            }
            Ok((turns, None))
        }

        // All prior text is re-sent, plus only the final image as a blob. Pure
        // image blobs carry no text and are dropped; other turns keep their
        // text; earlier images are not re-sent.
        ContinueKind::LastImageAllText => {
            let mut turns = Vec::new();
            for turn in non_system() {
                match &turn.image {
                    Some(_) if turn.content == IMAGE_LABEL => {}
                    Some(_) => turns.push(text_turn(turn)),
                    None => turns.push(turn.clone()),
                }
            }
            turns.push(image_blob(&final_image()?));
            Ok((turns, None))
        }

        // Only the final image is re-sent, with no prior text to frame it as the
        // model's output, so it is fed back on the new user turn instead.
        ContinueKind::LastImageOnly => Ok((Vec::new(), Some(final_image()?))),
    }
}

/// Maps stored context turns to request input. A turn carrying an image is sent
/// as a `user` image part with its content as the accompanying text; every other
/// turn is sent as plain text under its own role.
fn context_to_input(turns: &[Turn], conv_dir: &Path) -> Vec<InputMessage> {
    turns
        .iter()
        .map(|turn| match &turn.image {
            Some(file) => {
                InputMessage::user_image(conv_dir.join(file), turn.content.clone(), false)
            }

            None => InputMessage::text(turn.role, &turn.content),
        })
        .collect()
}

/// A copy of `turn` keeping just its authored text, dropping the image and the
/// metadata tied to it.
fn text_turn(turn: &Turn) -> Turn {
    Turn {
        role: turn.role,
        content: turn.content.clone(),
        image: None,
        revised_prompt: None,
        response_id: None,
    }
}

/// A "previous conversation" image blob: a `user` turn labelled [`IMAGE_LABEL`]
/// carrying the image fed back to the model.
fn image_blob(file: &str) -> Turn {
    Turn {
        role: Role::User,
        content: IMAGE_LABEL.to_owned(),
        image: Some(file.to_owned()),
        revised_prompt: None,
        response_id: None,
    }
}

/// Returns the file name of the final generated image in a conversation.
fn final_image_file(conversation: &[Turn]) -> Option<String> {
    conversation
        .iter()
        .rev()
        .find_map(|turn| turn.image.clone())
}

/// Returns the contents of the `system` turns stored at the start of a
/// conversation, in order.
fn stored_system_prompts(conversation: &[Turn]) -> Vec<String> {
    conversation
        .iter()
        .filter(|turn| turn.role == Role::System)
        .map(|turn| turn.content.clone())
        .collect()
}

/// Returns the most recent assistant `responseId` in a conversation, if any.
fn last_response_id(conversation: &[Turn]) -> Option<String> {
    conversation
        .iter()
        .rev()
        .find_map(|turn| turn.response_id.clone())
}
