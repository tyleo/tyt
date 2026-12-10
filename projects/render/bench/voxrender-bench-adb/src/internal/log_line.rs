/// An entry of `adb logcat -v epoch`.
#[derive(Clone, Debug, PartialEq)]
pub struct LogLine {
    /// The device's seconds since the epoch.
    pub time: f64,

    /// The process that logged the entry.
    pub pid: u32,

    /// The priority's letter: `V`, `D`, `I`, `W`, `E`, or `F`.
    pub level: char,

    pub tag: String,

    /// The Rust module path that the app's logger writes before a message.
    pub module: Option<String>,

    pub message: String,
}

impl LogLine {
    /// Reads `text`, or returns `None` for the lines logcat writes between
    /// its entries, such as `--------- beginning of main`.
    pub fn parse(text: &str) -> Option<Self> {
        let (time, rest) = text.trim_start().split_once(' ')?;
        let (pid, rest) = rest.trim_start().split_once(' ')?;
        let (_, rest) = rest.trim_start().split_once(' ')?;
        let (level, rest) = rest.trim_start().split_once(' ')?;

        let mut levels = level.chars();
        let level = levels.next().filter(|_| levels.next().is_none())?;

        let (tag, message) =
            (rest.split_once(": ")).or_else(|| Some((rest.strip_suffix(':')?, "")))?;

        let (module, message) = match message.split_once(": ") {
            Some((module, message)) if module.contains("::") && !module.contains(' ') => {
                (Some(module.to_owned()), message)
            }

            _ => (None, message),
        };

        Some(LogLine {
            time: time.parse().ok()?,
            pid: pid.parse().ok()?,
            level,
            tag: tag.trim().to_owned(),
            module,
            message: message.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_line_drops_its_module() {
        let line = LogLine::parse(
            "         1796922944.888 16361 16425 I voxrender-bench: \
             voxrender_bench_quest::pin_watch: pin: table 4",
        )
        .unwrap();

        assert_eq!(
            line,
            LogLine {
                time: 1796922944.888,
                pid: 16361,
                level: 'I',
                tag: "voxrender-bench".to_owned(),
                module: Some("voxrender_bench_quest::pin_watch".to_owned()),
                message: "pin: table 4".to_owned(),
            }
        );
    }

    #[test]
    fn a_padded_tag_trims() {
        let line = LogLine::parse(
            "         1796922945.200  1384  1647 I MRSS    : BOLT:HexagonTelemetry: Global DSP",
        )
        .unwrap();

        assert_eq!(line.pid, 1384);
        assert_eq!(line.tag, "MRSS");
        assert_eq!(line.module, None);
        assert_eq!(line.message, "BOLT:HexagonTelemetry: Global DSP");
    }

    #[test]
    fn an_empty_message_reads() {
        let line = LogLine::parse("1796922944.888 28261 28426 W Link:").unwrap();

        assert_eq!(line.tag, "Link");
        assert_eq!(line.message, "");
    }

    #[test]
    fn a_divider_is_no_entry() {
        assert_eq!(LogLine::parse("--------- beginning of main"), None);
    }
}
