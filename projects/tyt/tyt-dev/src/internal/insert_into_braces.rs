/// Inserts `entry` (its lines already indented) into the brace-delimited body
/// whose opening line matches `header`, keeping entries sorted by `key`.
/// Handles an empty `{}` body by expanding it. Returns `None` when no header
/// line is found, `Some(())` otherwise (including a no-op when `new_key` is
/// present).
pub fn insert_into_braces(
    lines: &mut Vec<String>,
    header: impl Fn(&str) -> bool,
    key: impl Fn(&str) -> Option<&str>,
    new_key: &str,
    entry: &[String],
) -> Option<()> {
    let open = lines.iter().position(|line| header(line.trim()))?;
    let indent: String = lines[open]
        .chars()
        .take_while(|character| character.is_whitespace())
        .collect();

    // An empty `{}` body: expand it around the new entry.
    if let Some(brace) = lines[open].find("{}") {
        let head = lines[open][..brace].to_string();
        let mut replacement = vec![format!("{head}{{")];
        replacement.extend(entry.iter().cloned());
        replacement.push(format!("{indent}}}"));
        lines.splice(open..=open, replacement);
        return Some(());
    }

    // Find the matching close brace by tracking depth from the opening line.
    let mut depth = 0i32;
    let mut close = open;
    'outer: for (index, line) in lines.iter().enumerate().skip(open) {
        for character in line.chars() {
            match character {
                '{' => depth += 1,

                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = index;
                        break 'outer;
                    }
                }

                _ => {}
            }
        }
    }

    // Already wired: leave it be.
    if lines[open + 1..close]
        .iter()
        .filter_map(|line| key(line))
        .any(|existing| existing == new_key)
    {
        return Some(());
    }

    // Insert before the first later entry (above its attributes and doc
    // comment), else before the closing brace.
    let mut insert_at = close;
    for index in open + 1..close {
        if let Some(found) = key(&lines[index])
            && found > new_key
        {
            let mut at = index;
            while at > open + 1
                && ["#[", "///"]
                    .iter()
                    .any(|mark| lines[at - 1].trim_start().starts_with(mark))
            {
                at -= 1;
            }
            insert_at = at;
            break;
        }
    }

    lines.splice(insert_at..insert_at, entry.iter().cloned());
    Some(())
}
