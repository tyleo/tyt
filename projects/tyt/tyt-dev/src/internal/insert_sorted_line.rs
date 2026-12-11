/// Inserts `new_line` among the lines matching `key`, keeping them sorted by
/// the key. Skips insertion when `name` is already present. An insertion before
/// an attributed or documented line lands above its attributes and doc comment
/// so they stay with it. Returns `None` when no line matches `key`.
pub fn insert_sorted_line(
    lines: &mut Vec<String>,
    new_line: &str,
    name: &str,
    key: impl Fn(&str) -> Option<&str>,
) -> Option<()> {
    let matches: Vec<(usize, &str)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| key(line).map(|found| (index, found)))
        .collect();
    let &(last, _) = matches.last()?;

    if matches.iter().any(|(_, found)| *found == name) {
        return Some(());
    }

    let insert_at = match matches.iter().find(|(_, found)| *found > name) {
        // Before the first later peer, above any attributes bound to it.
        Some(&(index, _)) => {
            let mut at = index;
            while at > 0
                && ["#[", "///"]
                    .iter()
                    .any(|mark| lines[at - 1].trim_start().starts_with(mark))
            {
                at -= 1;
            }
            at
        }

        // After the last peer.
        None => last + 1,
    };

    lines.insert(insert_at, new_line.to_string());
    Some(())
}
