use crate::plain_text;
use serde_json::{Map, Value};
use std::collections::HashSet;

/// Attachments that only repeat session setup.
const NOISE: [&str; 9] = [
    "command_permissions",
    "credential_org",
    "date",
    "deferred_tools_record",
    "hook_success",
    "prompt_snapshot",
    "remote_session_change",
    "session_context",
    "total_tokens_reminder",
];

/// The transcript `lines`, read from `path`, as plain text with images left out
/// and long text cut to `limit` characters. A pass is a Bash call whose id
/// `voxelizes` lists, or a failed voxelize command. Without that list every
/// voxelize command counts.
pub fn summarize_transcript(
    path: &str,
    lines: &str,
    voxelizes: Option<&HashSet<String>>,
    limit: usize,
) -> String {
    let entries: Vec<Map<String, Value>> = lines
        .lines()
        .filter_map(|line| match serde_json::from_str(line) {
            Ok(Value::Object(entry)) => Some(entry),

            _ => None,
        })
        .collect();
    let failed = failed_ids(&entries);
    let mut out = format!("# transcript {path}\n");
    let mut passes = 0;

    for entry in &entries {
        let kind = entry.get("type").unwrap_or(&Value::Null);

        if kind == "attachment" {
            let attachment = match entry.get("attachment") {
                Some(value) if truthy(value) => value.clone(),

                _ => Value::Object(Map::new()),
            };
            let attachment_type = attachment.get("type").and_then(Value::as_str);

            if !attachment_type.is_some_and(|t| NOISE.contains(&t)) {
                out.push_str(&format!(
                    "\n[attachment] {}\n",
                    cut(&attachment.to_string(), 300)
                ));
            }

            continue;
        }

        if entry.get("isMeta").is_some_and(truthy) {
            let content = entry
                .get("message")
                .and_then(|message| message.get("content"))
                .unwrap_or(&Value::Null);
            out.push_str(&format!(
                "\n[{} meta] {}\n",
                plain_text(kind),
                cut(&content.to_string(), 200)
            ));

            continue;
        }

        let kind = match kind.as_str() {
            Some(kind @ ("user" | "assistant")) => kind.to_uppercase(),

            _ => continue,
        };
        let content = entry
            .get("message")
            .and_then(|message| message.get("content"))
            .unwrap_or(&Value::Null);

        if let Value::String(text) = content {
            out.push_str(&format!("\n## {kind}\n{}\n", cut(text, limit)));
            continue;
        }

        for block in content.as_array().into_iter().flatten() {
            match block.get("type").and_then(Value::as_str) {
                Some("text") => {
                    let text = block.get("text").unwrap_or(&Value::Null);
                    out.push_str(&format!("\n## {kind} TEXT\n{}\n", cut_value(text, limit)));
                }

                Some("tool_use") => {
                    let name = block.get("name").unwrap_or(&Value::Null);
                    let input = block
                        .get("input")
                        .cloned()
                        .unwrap_or(Value::Object(Map::new()));

                    if name == "Bash" && is_pass(block, voxelizes, &failed) {
                        passes += 1;
                        out.push_str(&format!("\n## PASS {passes}\n"));
                    }

                    out.push_str(&format!(
                        "\n## TOOL {}\n{}\n",
                        plain_text(name),
                        tool_input(name, &input)
                    ));
                }

                Some("tool_result") => {
                    let parts = match block.get("content") {
                        Some(Value::Array(parts)) => Value::String(
                            parts
                                .iter()
                                .map(|part| match part.get("type").and_then(Value::as_str) {
                                    Some("text") => {
                                        plain_text(part.get("text").unwrap_or(&Value::Null))
                                    }

                                    _ => format!(
                                        "[{}]",
                                        plain_text(part.get("type").unwrap_or(&Value::Null))
                                    ),
                                })
                                .collect::<Vec<_>>()
                                .join("\n"),
                        ),

                        Some(value) if truthy(value) => value.clone(),

                        _ => Value::String(String::new()),
                    };
                    let flag = if block.get("is_error").is_some_and(truthy) {
                        " ERROR"
                    } else {
                        ""
                    };

                    out.push_str(&format!(
                        "\n## RESULT{flag}\n{}\n",
                        cut_value(&parts, limit)
                    ));
                }

                _ => {}
            }
        }
    }

    out.push_str(&format!("\n# {passes} passes\n"));
    out
}

/// The ids of the tool calls whose results came back as errors.
fn failed_ids(entries: &[Map<String, Value>]) -> HashSet<Option<String>> {
    entries
        .iter()
        .filter_map(|entry| entry.get("message"))
        .filter_map(|message| message.get("content")?.as_array())
        .flatten()
        .filter(|block| {
            block.get("type").and_then(Value::as_str) == Some("tool_result")
                && block.get("is_error").is_some_and(truthy)
        })
        .map(|block| {
            block
                .get("tool_use_id")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .collect()
}

/// Whether the Bash call `block` was a pass.
fn is_pass(
    block: &Value,
    voxelizes: Option<&HashSet<String>>,
    failed: &HashSet<Option<String>>,
) -> bool {
    let command = block
        .get("input")
        .and_then(|input| input.get("command"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let voxelize = command.contains("sdf-doc voxelize");
    let id = block.get("id").and_then(Value::as_str);

    match voxelizes {
        None => voxelize,

        Some(voxelizes) => {
            id.is_some_and(|id| voxelizes.contains(id))
                || (voxelize && failed.contains(&id.map(String::from)))
        }
    }
}

/// A tool call's input as the summary shows it.
fn tool_input(name: &Value, input: &Value) -> String {
    let field = |key: &str| input.get(key).unwrap_or(&Value::Null);
    let text = |key: &str| match input.get(key) {
        Some(value) => cut_value(value, usize::MAX),

        None => String::new(),
    };

    match name.as_str() {
        Some("Write") => format!(
            "{}\n{}",
            plain_text(field("file_path")),
            cut(&text("content"), 2500)
        ),

        Some("Edit") => format!(
            "{}\n--- old\n{}\n+++ new\n{}",
            plain_text(field("file_path")),
            cut(&text("old_string"), 1200),
            cut(&text("new_string"), 1200)
        ),

        Some("Bash") => match input.get("command") {
            Some(value) => plain_text(value),

            None => String::new(),
        },

        _ => cut(&input.to_string(), 1500),
    }
}

/// `value` cut to `n` characters: a string as itself, anything else as JSON.
fn cut_value(value: &Value, n: usize) -> String {
    match value {
        Value::String(text) => cut(text, n),

        other => cut(&other.to_string(), n),
    }
}

/// `text` cut to its first `n` characters, with a note of how many it lost.
fn cut(text: &str, n: usize) -> String {
    let total = text.chars().count();

    if total <= n {
        return text.into();
    }

    let head: String = text.chars().take(n).collect();

    format!("{head}\n... [{} more chars]", total - n)
}

/// Whether `value` holds anything: not null, false, zero, or empty.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,

        Value::Bool(b) => *b,

        Value::Number(n) => n.as_f64() != Some(0.0),

        Value::String(s) => !s.is_empty(),

        Value::Array(items) => !items.is_empty(),

        Value::Object(fields) => !fields.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use crate::summarize_transcript;
    use std::collections::HashSet;

    const LINES: &str = r#"{"type":"user","message":{"content":"make a chair"}}
not json
{"type":"attachment","attachment":{"type":"date","date":"x"}}
{"type":"attachment","attachment":{"type":"skill","name":"é"}}
{"type":"assistant","message":{"content":[{"type":"text","text":"ok"},{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"vxl sdf-doc voxelize a.sdfj"}}]}}
{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","is_error":true,"content":[{"type":"text","text":"boom"},{"type":"image"}]}]}}
{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t2","name":"Read","input":{"file_path":"/a"}}]}}
"#;

    #[test]
    fn summarizes_each_kind_of_entry() {
        let summary = summarize_transcript("/p.jsonl", LINES, None, 4000);

        assert_eq!(
            summary,
            "# transcript /p.jsonl\n\
             \n## USER\nmake a chair\n\
             \n[attachment] {\"type\":\"skill\",\"name\":\"é\"}\n\
             \n## ASSISTANT TEXT\nok\n\
             \n## PASS 1\n\
             \n## TOOL Bash\nvxl sdf-doc voxelize a.sdfj\n\
             \n## RESULT ERROR\nboom\n[image]\n\
             \n## TOOL Read\n{\"file_path\":\"/a\"}\n\
             \n# 1 passes\n"
        );
    }

    #[test]
    fn a_voxelize_log_picks_the_passes() {
        let logged: HashSet<String> = HashSet::new();
        let summary = summarize_transcript("/p", LINES, Some(&logged), 4000);

        // t1 failed, so it still counts as a pass.
        assert!(summary.ends_with("\n# 1 passes\n"));
    }

    #[test]
    fn long_text_is_cut_with_a_count() {
        let lines = r#"{"type":"user","message":{"content":"abcdef"}}"#;
        let summary = summarize_transcript("/p", lines, None, 4);

        assert!(summary.contains("\n## USER\nabcd\n... [2 more chars]\n"));
    }
}
