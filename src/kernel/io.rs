use anyhow::Result;
use std::fs;

#[derive(Debug, Clone)]
pub struct BlockDevice {
    pub name: String,
    pub scheduler: String,
    pub available_schedulers: Vec<String>,
    pub read_ahead_kb: u32,
}

#[derive(Debug, Clone)]
pub struct IoParams {
    pub devices: Vec<BlockDevice>,
}

impl IoParams {
    pub fn read() -> Self {
        let devices = discover_devices();
        Self { devices }
    }

    pub fn apply(&self) -> Result<()> {
        for dev in &self.devices {
            let base = format!("/sys/block/{}", dev.name);
            let _ = fs::write(format!("{base}/queue/scheduler"), &dev.scheduler);
            let _ = fs::write(
                format!("{base}/queue/read_ahead_kb"),
                dev.read_ahead_kb.to_string(),
            );
        }
        Ok(())
    }
}

fn discover_devices() -> Vec<BlockDevice> {
    let Ok(entries) = fs::read_dir("/sys/block") else {
        return vec![];
    };

    entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            // skip loop, ram, zram devices
            if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("zram") {
                return None;
            }
            let base = format!("/sys/block/{name}");
            let scheduler = read_active_scheduler(&format!("{base}/queue/scheduler"))?;
            let available_schedulers =
                read_available_schedulers(&format!("{base}/queue/scheduler"));
            let read_ahead_kb = fs::read_to_string(format!("{base}/queue/read_ahead_kb"))
                .ok()?
                .trim()
                .parse()
                .unwrap_or(128);

            Some(BlockDevice {
                name,
                scheduler,
                available_schedulers,
                read_ahead_kb,
            })
        })
        .collect()
}

fn read_active_scheduler(path: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    // active scheduler is wrapped in [brackets]
    content
        .split_whitespace()
        .find(|s| s.starts_with('[') && s.ends_with(']'))
        .map(|s| s.trim_matches(['[', ']']).to_string())
}

fn read_available_schedulers(path: &str) -> Vec<String> {
    let content = fs::read_to_string(path).unwrap_or_default();
    content
        .split_whitespace()
        .map(|s| s.trim_matches(['[', ']']).to_string())
        .collect()
}
