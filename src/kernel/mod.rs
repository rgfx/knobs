pub mod cpu;
pub mod io;
pub mod memory;
pub mod telemetry;

use anyhow::Result;

/// Full snapshot of all kernel state knobs can read/write
#[derive(Debug, Clone)]
pub struct KernelState {
    pub memory: memory::MemoryParams,
    pub cpu: cpu::CpuParams,
    pub io: io::IoParams,
    pub telemetry: telemetry::Telemetry,
}

impl KernelState {
    pub fn read() -> Self {
        Self {
            memory: memory::MemoryParams::read(),
            cpu: cpu::CpuParams::read(),
            io: io::IoParams::read(),
            telemetry: telemetry::Telemetry::read(),
        }
    }

    pub fn apply(&self) -> Result<()> {
        self.memory.apply()?;
        self.cpu.apply()?;
        self.io.apply()?;
        Ok(())
    }

    pub fn refresh_telemetry(&mut self) {
        self.telemetry = telemetry::Telemetry::read();
    }
}
