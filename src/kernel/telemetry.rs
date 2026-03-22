use std::fs;

#[derive(Debug, Clone, Default)]
pub struct PsiStat {
    pub some_avg10: f32,
    pub some_avg60: f32,
    pub full_avg10: f32,
    pub full_avg60: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Telemetry {
    pub cpu_pressure: PsiStat,
    pub memory_pressure: PsiStat,
    pub io_pressure: PsiStat,
    pub swap_in: u64,
    pub swap_out: u64,
    pub pgmajfault: u64,
}

impl Telemetry {
    pub fn read() -> Self {
        Self {
            cpu_pressure: read_psi("/proc/pressure/cpu"),
            memory_pressure: read_psi("/proc/pressure/memory"),
            io_pressure: read_psi("/proc/pressure/io"),
            swap_in: read_vmstat("pswpin"),
            swap_out: read_vmstat("pswpout"),
            pgmajfault: read_vmstat("pgmajfault"),
        }
    }
}

fn read_psi(path: &str) -> PsiStat {
    let content = fs::read_to_string(path).unwrap_or_default();
    let mut stat = PsiStat::default();

    for line in content.lines() {
        let is_some = line.starts_with("some");
        let is_full = line.starts_with("full");
        if !is_some && !is_full {
            continue;
        }
        for part in line.split_whitespace() {
            if let Some(val) = part.strip_prefix("avg10=") {
                let v: f32 = val.parse().unwrap_or(0.0);
                if is_some {
                    stat.some_avg10 = v;
                }
                if is_full {
                    stat.full_avg10 = v;
                }
            }
            if let Some(val) = part.strip_prefix("avg60=") {
                let v: f32 = val.parse().unwrap_or(0.0);
                if is_some {
                    stat.some_avg60 = v;
                }
                if is_full {
                    stat.full_avg60 = v;
                }
            }
        }
    }
    stat
}

fn read_vmstat(key: &str) -> u64 {
    let content = fs::read_to_string("/proc/vmstat").unwrap_or_default();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() == Some(key) {
            return parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    0
}
