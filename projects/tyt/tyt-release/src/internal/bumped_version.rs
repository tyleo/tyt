use crate::{BumpKind, Error, Result};
use std::{num::ParseIntError, result::Result as StdResult};

/// `version` after a bump of `kind`. A breaking bump of a `0.x` version raises
/// the minor number, since cargo treats `0.2.3` to `0.2.4` as compatible.
pub fn bumped_version(version: &str, kind: BumpKind) -> Result<String> {
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse::<u64>())
        .collect::<StdResult<_, ParseIntError>>()
        .map_err(|_| Error::Release(format!("{version} is no major.minor.patch version")))?;

    let [major, minor, patch] = parts[..] else {
        return Err(Error::Release(format!(
            "{version} is no major.minor.patch version"
        )));
    };

    Ok(match kind {
        BumpKind::New => version.to_string(),
        BumpKind::Patch => format!("{major}.{minor}.{}", patch + 1),
        BumpKind::Breaking if major == 0 => format!("0.{}.0", minor + 1),
        BumpKind::Breaking => format!("{}.0.0", major + 1),
    })
}

#[cfg(test)]
mod tests {
    use crate::{BumpKind, bumped_version};

    #[test]
    fn bumps_each_kind() {
        assert_eq!(bumped_version("0.2.3", BumpKind::Patch).unwrap(), "0.2.4");
        assert_eq!(
            bumped_version("0.2.3", BumpKind::Breaking).unwrap(),
            "0.3.0"
        );
        assert_eq!(
            bumped_version("1.2.3", BumpKind::Breaking).unwrap(),
            "2.0.0"
        );
        assert_eq!(bumped_version("0.2.3", BumpKind::New).unwrap(), "0.2.3");
    }

    #[test]
    fn rejects_a_version_with_a_suffix() {
        assert!(bumped_version("0.2.3-alpha", BumpKind::Patch).is_err());
        assert!(bumped_version("0.2", BumpKind::Patch).is_err());
    }
}
