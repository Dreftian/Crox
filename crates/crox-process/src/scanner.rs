/// Lightweight snapshot of a running OS process (read-only).
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub threads: u32,
    pub ram_mb: f32,
}

#[cfg(windows)]
pub fn scan_processes() -> Vec<ProcessInfo> {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    let mut results = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return results;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if !name.is_empty() && entry.th32ProcessID != 0 {
                    let mut ram_mb = 0.0f32;
                    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                    if !h.is_null() {
                        let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
                        pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
                        if K32GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0 {
                            ram_mb = pmc.WorkingSetSize as f32 / 1_048_576.0;
                        }
                        CloseHandle(h);
                    }
                    results.push(ProcessInfo {
                        pid: entry.th32ProcessID,
                        name,
                        threads: entry.cntThreads,
                        ram_mb,
                    });
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
    }
    results.sort_by(|a, b| b.ram_mb.partial_cmp(&a.ram_mb).unwrap_or(std::cmp::Ordering::Equal));
    results
}

#[cfg(not(windows))]
pub fn scan_processes() -> Vec<ProcessInfo> {
    Vec::new()
}

pub fn find_running_by_name(processes: &[ProcessInfo], exe_name: &str) -> Option<ProcessInfo> {
    let needle = exe_name.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    processes.iter().find(|p| p.name.to_lowercase() == needle).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_current_os_processes() {
        let list = scan_processes();
        #[cfg(windows)]
        assert!(!list.is_empty(), "expected running Windows processes");
        let _ = find_running_by_name(&list, "nonexistent_game_xyz.exe");
    }
}