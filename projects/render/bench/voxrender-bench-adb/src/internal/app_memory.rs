use crate::{Dependencies, Error, Result, adb_shell};
use std::fmt::{Display, Formatter, Result as FmtResult};

/// The megabytes of memory the app holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppMemory {
    /// What the GPU's driver holds for the app.
    pub gpu: u64,

    /// The most the GPU's driver has held for the app.
    pub gpu_most: u64,

    /// The app's resident memory.
    pub resident: u64,
}

impl AppMemory {
    /// Reads the memory of the app's process `pid` from the GPU's driver and
    /// the process's status. Returns `None` while the process holds no GPU
    /// memory yet or has ended.
    pub fn read(dependencies: &impl Dependencies, pid: u32) -> Result<Option<Self>> {
        let kgsl = format!("/sys/class/kgsl/kgsl/proc/{pid}");
        let kernel = format!("{kgsl}/kernel");
        let kernel_max = format!("{kgsl}/kernel_max");
        let status = format!("/proc/{pid}/status");

        // `cat` fails on the files of a process that holds no GPU memory or
        // has ended.
        let Ok(text) = adb_shell(dependencies, &["cat", &kernel, &kernel_max, &status]) else {
            return Ok(None);
        };

        Self::parse(&text).map(Some).ok_or(Error::Memory { text })
    }

    /// Reads `text`: the driver's two byte counts, then the process's
    /// status.
    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let gpu: u64 = lines.next()?.trim().parse().ok()?;
        let gpu_most: u64 = lines.next()?.trim().parse().ok()?;

        let resident: u64 = lines
            .find_map(|line| line.strip_prefix("VmRSS:"))?
            .trim()
            .strip_suffix("kB")?
            .trim()
            .parse()
            .ok()?;

        Some(AppMemory {
            gpu: gpu >> 20,
            gpu_most: gpu_most >> 20,
            resident: resident >> 10,
        })
    }

    /// The most of each of the two's values.
    pub fn most(self, other: Self) -> Self {
        AppMemory {
            gpu: self.gpu.max(other.gpu),
            gpu_most: self.gpu_most.max(other.gpu_most),
            resident: self.resident.max(other.resident),
        }
    }
}

impl Display for AppMemory {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "gpu {} MB, most {} MB, resident {} MB",
            self.gpu, self.gpu_most, self.resident
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counts_read_as_megabytes() {
        let text = "1641021440\n1677721600\nName:\tvoxrenderbench\nVmRSS:\t 2150400 kB\n";

        assert_eq!(
            AppMemory::parse(text),
            Some(AppMemory {
                gpu: 1565,
                gpu_most: 1600,
                resident: 2100,
            })
        );
    }

    #[test]
    fn text_without_the_counts_reads_as_none() {
        assert_eq!(
            AppMemory::parse("1641021440\nName:\tvoxrenderbench\n"),
            None
        );
    }
}
