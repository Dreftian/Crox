//! Sonda real de hardware, sistema operativo y antivirus (equivalente en Rust puro a
//! `ACTION_GET_HARDWARE_PROBE` / `ACTION_GET_INSTALLED_AV_PRODUCTS` de `WandAuxiliaryService.exe`).
//! Solo lectura, sin privilegios elevados y sin dependencias externas adicionales.

use serde_json::{json, Value};

use crate::telemetry::{read_system_telemetry, SystemTelemetry};

#[derive(Debug, Clone, Default)]
pub struct HardwareProbe {
    pub os: String,
    pub cpu_arch: String,
    pub cpu_identifier: String,
    pub computer_name: String,
    pub logical_cores: usize,
    pub page_size_bytes: u32,
    pub uptime_secs: u64,
    pub memory: SystemTelemetry,
    pub av_products: Vec<String>,
}

impl HardwareProbe {
    pub fn to_json(&self) -> Value {
        json!({
            "os": self.os,
            "cpu_arch": self.cpu_arch,
            "cpu_identifier": self.cpu_identifier,
            "computer_name": self.computer_name,
            "logical_cores": self.logical_cores,
            "page_size_bytes": self.page_size_bytes,
            "uptime_secs": self.uptime_secs,
            "memory": {
                "total_ram_mb": self.memory.total_ram_mb,
                "used_ram_mb": self.memory.used_ram_mb,
                "avail_ram_mb": self.memory.avail_ram_mb,
                "memory_load_pct": self.memory.memory_load_pct,
                "self_ram_mb": self.memory.self_ram_mb,
            },
            "av_products": self.av_products,
        })
    }
}

/// Lee la información de hardware/OS de forma rápida (sin invocar PowerShell ni WMI).
pub fn probe_hardware(av_products: Vec<String>) -> HardwareProbe {
    let memory = read_system_telemetry();
    let logical_cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let cpu_identifier = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| std::env::consts::ARCH.to_string());
    let computer_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "localhost".to_string());
    let (page_size_bytes, uptime_secs) = read_sys_metrics();
    HardwareProbe {
        os: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
        cpu_arch: std::env::consts::ARCH.to_string(),
        cpu_identifier,
        computer_name,
        logical_cores,
        page_size_bytes,
        uptime_secs,
        memory,
        av_products,
    }
}

#[cfg(windows)]
fn read_sys_metrics() -> (u32, u64) {
    use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, GetTickCount64, SYSTEM_INFO};
    unsafe {
        let mut si: SYSTEM_INFO = std::mem::zeroed();
        GetSystemInfo(&mut si);
        let uptime = GetTickCount64() / 1000;
        (si.dwPageSize, uptime)
    }
}

#[cfg(not(windows))]
fn read_sys_metrics() -> (u32, u64) {
    (4096, 0)
}

/// Consulta `root/SecurityCenter2:AntiVirusProduct` en solo lectura (Windows).
/// Llamar desde un hilo en segundo plano para no bloquear el renderizado de la UI.
#[cfg(windows)]
pub fn detect_installed_av_products() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct -ErrorAction SilentlyContinue | Select-Object -ExpandProperty displayName",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(output) = out else { return Vec::new(); };
    if !output.status.success() { return Vec::new(); }
    let mut names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(not(windows))]
pub fn detect_installed_av_products() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_probe_reports_sane_host_metrics() {
        let p = probe_hardware(vec!["Windows Defender".to_string()]);
        assert!(p.logical_cores >= 1);
        assert!(p.page_size_bytes >= 4096);
        assert_eq!(p.av_products, vec!["Windows Defender".to_string()]);
        let j = p.to_json();
        assert_eq!(j["logical_cores"].as_u64().unwrap(), p.logical_cores as u64);
        #[cfg(windows)]
        assert!(p.memory.total_ram_mb > 0);
    }
}