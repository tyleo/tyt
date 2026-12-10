/// Each failed tool call in a transcript `summary` cut to 600 characters, as
/// `-- ## TOOL <name>: <command head>` with up to four lines of the error.
pub fn transcript_errors(summary: &str) -> String {
    let lines: Vec<&str> = summary.lines().collect();
    let mut out = String::new();
    let (mut tool, mut command) = ("", "");
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index];

        if line.starts_with("## TOOL ") {
            tool = line;
            command = lines.get(index + 1).copied().unwrap_or("");
            index += 2;
            continue;
        }

        if line.starts_with("## RESULT ERROR") {
            let head: String = command.chars().take(160).collect();
            out.push_str(&format!("-- {tool}: {head}\n"));
            index += 1;

            for _ in 0..4 {
                match lines.get(index) {
                    Some(line) if !line.is_empty() => {
                        out.push_str(&format!("   {line}\n"));
                        index += 1;
                    }

                    _ => break,
                }
            }
        }

        index += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use crate::transcript_errors;

    #[test]
    fn each_error_follows_its_command() {
        let summary = "\n## TOOL Bash\nvxl sdf-doc build a.ts\n\n## RESULT ERROR\nline 1\nline 2\n\n## TOOL Read\n/a\n\n## RESULT\nfine\n";

        assert_eq!(
            transcript_errors(summary),
            "-- ## TOOL Bash: vxl sdf-doc build a.ts\n   line 1\n   line 2\n"
        );
    }
}
