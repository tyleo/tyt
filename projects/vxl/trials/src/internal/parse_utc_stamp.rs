use crate::{Result, trial_error};
use std::{
    ops::Range,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// The time a `%Y-%m-%dT%H:%M:%SZ` stamp names.
pub fn parse_utc_stamp(stamp: &str) -> Result<SystemTime> {
    let fail = || trial_error(format!("{stamp} is no %Y-%m-%dT%H:%M:%SZ stamp"));
    let stamp = stamp.trim();
    let bytes = stamp.as_bytes();

    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return Err(fail());
    }

    let field = |range: Range<usize>| -> Result<i64> { stamp[range].parse().map_err(|_| fail()) };
    let days = days_from_civil(field(0..4)?, field(5..7)?, field(8..10)?);
    let seconds = days * 86_400 + field(11..13)? * 3600 + field(14..16)? * 60 + field(17..19)?;

    u64::try_from(seconds)
        .map(|seconds| UNIX_EPOCH + Duration::from_secs(seconds))
        .map_err(|_| fail())
}

/// The days from 1970-01-01 to the date, by Howard Hinnant's
/// `days_from_civil`.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;

    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use crate::{parse_utc_stamp, utc_stamp};

    #[test]
    fn a_stamp_reads_back_to_its_time() {
        for stamp in [
            "1970-01-01T00:00:00Z",
            "2026-02-28T23:59:59Z",
            "2028-02-29T12:00:00Z",
        ] {
            assert_eq!(utc_stamp(parse_utc_stamp(stamp).unwrap()), stamp);
        }
    }

    #[test]
    fn a_malformed_stamp_errors() {
        assert!(parse_utc_stamp("2026-10-11 12:04:05").is_err());
    }
}
