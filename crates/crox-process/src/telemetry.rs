/// Real Windows hardware memory telemetry (equivalent to `GlobalMemoryStatusEx` in WandAuxiliaryService).
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemTelemetry {
    pub total_ram_mb: u64,
    pub used_ram_mb: u64,
    pub avail_ram_mb: u64,
    pub memory_load_pct: u32,
    pub self_ram_mb: f32,
}

#[cfg(windows)]
pub fn read_system_telemetry() -> SystemTelemetry {
    use std::mem::size_of;
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut out = SystemTelemetry::default();
    unsafe {
        let mut ms: MEMORYSTATUSEX = std::mem::zeroed();
        ms.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut ms) != 0 {
            out.total_ram_mb = ms.ullTotalPhys / 1_048_576;
            out.avail_ram_mb = ms.ullAvailPhys / 1_048_576;
            out.used_ram_mb = out.total_ram_mb.saturating_sub(out.avail_ram_mb);
            out.memory_load_pct = ms.dwMemoryLoad;
        }
        let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            out.self_ram_mb = pmc.WorkingSetSize as f32 / 1_048_576.0;
        }
    }
    out
}

#[cfg(not(windows))]
pub fn read_system_telemetry() -> SystemTelemetry {
    SystemTelemetry::default()
}