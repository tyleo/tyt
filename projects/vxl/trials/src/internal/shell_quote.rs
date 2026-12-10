/// `word` quoted for a POSIX shell.
pub fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use crate::shell_quote;

    #[test]
    fn single_quotes_close_and_reopen() {
        assert_eq!(shell_quote("/a b/tyt"), "'/a b/tyt'");
        assert_eq!(shell_quote("it's"), r"'it'\''s'");
    }
}
