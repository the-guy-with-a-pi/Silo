use serde::Serialize;
#[cfg(target_os = "windows")]
use std::process::Command;
use tauri::command;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostTelemetry {
    pub gpu_memory_used_bytes: Option<u64>,
    pub system_memory_total_bytes: Option<u64>,
    pub system_memory_free_bytes: Option<u64>,
    pub gpu_temperature_celsius: Option<f64>,
    pub source: String,
    pub note: Option<String>,
}

#[cfg(target_os = "windows")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindowsMemorySample {
    gpu_memory_used_bytes: u64,
    system_memory_total_bytes: u64,
    system_memory_free_bytes: u64,
}

#[command]
pub fn host_telemetry() -> Result<HostTelemetry, String> {
    #[cfg(target_os = "windows")]
    {
        return windows_telemetry();
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(HostTelemetry {
            gpu_memory_used_bytes: None,
            system_memory_total_bytes: None,
            system_memory_free_bytes: None,
            gpu_temperature_celsius: None,
            source: "No native sensor provider is configured for this platform".to_string(),
            note: Some(
                "Temperature and live VRAM need platform-specific telemetry support.".to_string(),
            ),
        })
    }
}

#[cfg(target_os = "windows")]
fn windows_telemetry() -> Result<HostTelemetry, String> {
    let script = "$gpu=(Get-CimInstance -Namespace root\\cimv2 -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory | Measure-Object -Property DedicatedUsage -Sum).Sum; $os=Get-CimInstance Win32_OperatingSystem; [ordered]@{gpuMemoryUsedBytes=[long]$gpu;systemMemoryTotalBytes=[long]$os.TotalVisibleMemorySize*1024;systemMemoryFreeBytes=[long]$os.FreePhysicalMemory*1024}|ConvertTo-Json -Compress";
    let mut command = Command::new("powershell.exe");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "Windows GPU/RAM telemetry failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let sample: WindowsMemorySample =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    Ok(HostTelemetry {
        gpu_memory_used_bytes: Some(sample.gpu_memory_used_bytes),
        system_memory_total_bytes: Some(sample.system_memory_total_bytes),
        system_memory_free_bytes: Some(sample.system_memory_free_bytes),
        gpu_temperature_celsius: None,
        source: "Windows GPU and operating-system memory counters".to_string(),
        note: Some("GPU memory is summed across adapters. Temperature is not collected by this build; it requires a vendor-specific sensor integration.".to_string()),
    })
}
