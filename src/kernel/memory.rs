use anyhow::Result;
use std::fs;

#[derive(Debug, Clone)]
pub struct MemoryParams {
    pub swappiness: u32,
    pub vfs_cache_pressure: u32,
    pub dirty_ratio: u32,
    pub dirty_background_ratio: u32,
    pub max_map_count: u64,
    pub thp: ThpMode,
    pub zswap_enabled: bool,
    pub zswap_compressor: String,
    pub ksm: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThpMode {
    Always,
    Madvise,
    Never,
}

impl ThpMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThpMode::Always => "always",
            ThpMode::Madvise => "madvise",
            ThpMode::Never => "never",
        }
    }

    #[allow(dead_code)]
    pub fn all() -> &'static [ThpMode] {
        &[ThpMode::Always, ThpMode::Madvise, ThpMode::Never]
    }
}

impl MemoryParams {
    pub fn read() -> Self {
        Self {
            swappiness: read_u32("/proc/sys/vm/swappiness").unwrap_or(60),
            vfs_cache_pressure: read_u32("/proc/sys/vm/vfs_cache_pressure").unwrap_or(100),
            dirty_ratio: read_u32("/proc/sys/vm/dirty_ratio").unwrap_or(20),
            dirty_background_ratio: read_u32("/proc/sys/vm/dirty_background_ratio").unwrap_or(10),
            max_map_count: read_u64("/proc/sys/vm/max_map_count").unwrap_or(65530),
            thp: read_thp(),
            zswap_enabled: fs::read_to_string("/sys/module/zswap/parameters/enabled")
                .unwrap_or_default()
                .trim()
                == "Y",
            zswap_compressor: fs::read_to_string("/sys/module/zswap/parameters/compressor")
                .unwrap_or_default()
                .trim()
                .to_string(),
            ksm: read_u32("/sys/kernel/mm/ksm/run").unwrap_or(0) == 1,
        }
    }

    pub fn apply(&self) -> Result<()> {
        write_sysctl("/proc/sys/vm/swappiness", self.swappiness)?;
        write_sysctl("/proc/sys/vm/vfs_cache_pressure", self.vfs_cache_pressure)?;
        write_sysctl("/proc/sys/vm/dirty_ratio", self.dirty_ratio)?;
        write_sysctl(
            "/proc/sys/vm/dirty_background_ratio",
            self.dirty_background_ratio,
        )?;
        write_sysctl("/proc/sys/vm/max_map_count", self.max_map_count)?;
        fs::write(
            "/sys/kernel/mm/transparent_hugepage/enabled",
            self.thp.as_str(),
        )?;
        let _ = fs::write(
            "/sys/module/zswap/parameters/enabled",
            if self.zswap_enabled { "Y" } else { "N" },
        );
        let _ = fs::write(
            "/sys/kernel/mm/ksm/run",
            if self.ksm { "1" } else { "0" },
        );
        Ok(())
    }
}

fn read_u32(path: &str) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_u64(path: &str) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_thp() -> ThpMode {
    let content =
        fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled").unwrap_or_default();
    if content.contains("[always]") {
        ThpMode::Always
    } else if content.contains("[never]") {
        ThpMode::Never
    } else {
        ThpMode::Madvise
    }
}

fn write_sysctl<T: std::fmt::Display>(path: &str, value: T) -> Result<()> {
    fs::write(path, format!("{value}"))?;
    Ok(())
}
