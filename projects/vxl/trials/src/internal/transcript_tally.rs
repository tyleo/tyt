use crate::{Result, trial_error};
use regex::Regex;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

/// What a session's transcript records about its tool calls and context.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TranscriptTally {
    /// Each tool call's name and input by id.
    pub calls: HashMap<String, (String, Value)>,

    /// The ids of the calls whose results came back as errors.
    pub failed: HashSet<String>,

    /// The largest context a request carried, in tokens.
    pub peak_context: f64,

    /// The times the session compacted its context.
    pub compactions: usize,
}

impl TranscriptTally {
    /// Tallies the transcript `lines`, one JSON entry each.
    pub fn from_lines(lines: &str) -> Result<TranscriptTally> {
        let mut tally = TranscriptTally::default();

        for line in lines.lines().filter(|line| !line.trim().is_empty()) {
            let entry: Value = serde_json::from_str(line)
                .map_err(|e| trial_error(format!("a transcript line is no JSON: {e}")))?;

            if entry
                .get("isCompactSummary")
                .is_some_and(|v| v.as_bool() == Some(true))
                || entry.get("subtype").and_then(Value::as_str) == Some("compact_boundary")
            {
                tally.compactions += 1;
            }

            let message = entry.get("message").unwrap_or(&Value::Null);
            let context: f64 = [
                "input_tokens",
                "cache_read_input_tokens",
                "cache_creation_input_tokens",
            ]
            .iter()
            .filter_map(|key| message.get("usage")?.get(key)?.as_f64())
            .sum();
            tally.peak_context = tally.peak_context.max(context);

            for block in message
                .get("content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                match block.get("type").and_then(Value::as_str) {
                    Some("tool_use") => {
                        let id = block.get("id").and_then(Value::as_str).unwrap_or_default();
                        let name = block
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let input = match block.get("input") {
                            Some(input @ Value::Object(_)) => input.clone(),

                            _ => Value::Object(Map::new()),
                        };
                        tally.calls.insert(id.into(), (name.into(), input));
                    }

                    Some("tool_result")
                        if block.get("is_error").and_then(Value::as_bool) == Some(true) =>
                    {
                        let id = block
                            .get("tool_use_id")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        tally.failed.insert(id.into());
                    }

                    _ => {}
                }
            }
        }

        Ok(tally)
    }

    /// The Bash commands by call id.
    pub fn commands(&self) -> HashMap<&str, &str> {
        self.calls
            .iter()
            .filter(|(_, (name, _))| name == "Bash")
            .map(|(id, (_, input))| {
                (
                    id.as_str(),
                    input.get("command").and_then(Value::as_str).unwrap_or(""),
                )
            })
            .collect()
    }

    /// The ids of the Bash calls that ran vxl.
    pub fn vxl_calls(&self) -> HashSet<&str> {
        let vxl = Regex::new(r"(^|[;&|(\s])vxl\s").expect("the pattern compiles");

        self.commands()
            .into_iter()
            .filter(|(_, command)| vxl.is_match(command))
            .map(|(id, _)| id)
            .collect()
    }

    /// The calls that read a file of the session's skill.
    pub fn skill_reads(&self) -> usize {
        let shell_read = Regex::new(
            r"\b(cat|head|tail|sed|grep|rg|awk|less)\b[^;&|]*(\.claude/skills/|references/)\S*\.md",
        )
        .expect("the pattern compiles");

        self.calls
            .values()
            .filter(|(name, input)| {
                let field = |key: &str| input.get(key).and_then(Value::as_str);

                match name.as_str() {
                    "Read" | "Grep" => field("file_path")
                        .or_else(|| field("path"))
                        .unwrap_or("")
                        .contains("/.claude/skills/"),

                    "Bash" => shell_read.is_match(field("command").unwrap_or("")),

                    _ => false,
                }
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use crate::TranscriptTally;

    const LINES: &str = r#"{"message":{"usage":{"input_tokens":10,"cache_read_input_tokens":1000},"content":[{"type":"tool_use","id":"a","name":"Bash","input":{"command":"cd x && vxl sdf-doc build m.ts"}},{"type":"tool_use","id":"b","name":"Read","input":{"file_path":"/s/.claude/skills/vxl-model/SKILL.md"}},{"type":"tool_use","id":"c","name":"Bash","input":{"command":"grep -n coat .claude/skills/vxl-model/SKILL.md"}}]}}
{"message":{"content":[{"type":"tool_result","tool_use_id":"a","is_error":true}]}}
{"type":"system","subtype":"compact_boundary"}
"#;

    #[test]
    fn calls_errors_and_context_tally() {
        let tally = TranscriptTally::from_lines(LINES).unwrap();

        assert_eq!(tally.calls.len(), 3);
        assert!(tally.failed.contains("a"));
        assert_eq!(tally.peak_context, 1010.0);
        assert_eq!(tally.compactions, 1);
        assert_eq!(tally.vxl_calls().into_iter().collect::<Vec<_>>(), ["a"]);
        assert_eq!(tally.skill_reads(), 2);
    }
}
