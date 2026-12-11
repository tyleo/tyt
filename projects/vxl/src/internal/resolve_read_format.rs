use crate::Result;
use std::{
    io::{Error as IOError, ErrorKind},
    path::Path,
};

/// The format to read the `what` file at `path` as: `from` when given, else
/// the format `from_extension` reads off its extension. Errors, naming `flag`,
/// when neither gives one.
pub fn resolve_read_format<F>(
    from: Option<F>,
    path: &Path,
    from_extension: fn(&str) -> Option<F>,
    what: &str,
    flag: &str,
) -> Result<F> {
    from.or_else(|| from_extension(path.extension()?.to_str()?))
        .ok_or_else(|| {
            IOError::new(
                ErrorKind::InvalidInput,
                format!(
                    "could not infer the {what} format from `{}`; pass {flag}",
                    path.display()
                ),
            )
            .into()
        })
}

#[cfg(test)]
mod tests {
    use crate::resolve_read_format;
    use std::path::Path;
    use voxconv::ReadFormat;

    #[test]
    fn an_unknown_extension_needs_the_flag() {
        let error = resolve_read_format(
            None,
            Path::new("props.bin"),
            ReadFormat::from_extension,
            "source",
            "--source-from",
        )
        .unwrap_err()
        .to_string();

        assert!(error.contains("pass --source-from"), "{error}");
    }
}
