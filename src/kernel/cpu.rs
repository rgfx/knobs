use anyhow::Result;
use std::fs;

#[derive(Debug, Clone)]
pub struct CpuParams {
    pub governor: String,
    pub available_governors: Vec<String>,
    pub autogroup: bool,
}

impl CpuParams {
    pub fn read() -> Self {
        Self {
            governor: read_governor(),
            available_governors: read_available_governors(),
            autogroup: read_u32("/proc/sys/kernel/sched_autogroup_enabled")
                .map(|v| v == 1)
                .unwrap_or(true),
        }
    }

    pub fn apply(&self) -> Result<()> {
        // apply governor to all cores
        let entries = fs::read_dir("/sys/devices/system/cpu")?;
        for entry in entries.flatten() {
            let path = entry.path().join("cpufreq/scaling_governor");
            if path.exists() {
                let _ = fs::write(&path, &self.governor);
            }
        }
        write_sysctl(
            "/proc/sys/kernel/sched_autogroup_enabled",
            if self.autogroup { 1 } else { 0 },
        )?;
        Ok(())
    }
}

fn read_governor() -> String {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn read_available_governors() -> Vec<String> {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_available_governors")
        .unwrap_or_default()
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn read_u32(path: &str) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn write_sysctl<T: std::fmt::Display>(path: &str, value: T) -> Result<()> {
    fs::write(path, format!("{value}"))?;
    Ok(())
}
