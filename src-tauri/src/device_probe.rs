use std::{path::Path, process::Command};

#[derive(Default)]
pub struct DeviceInfo {
    pub backend: Option<String>,
    pub names: Option<String>,
}

pub fn probe_devices(server: &Path) -> Result<DeviceInfo, String> {
    let mut command = Command::new(server);
    command.arg("--list-devices");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command
        .output()
        .map_err(|error| format!("Could not inspect llama.cpp devices: {error}"))?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() {
        return Err(format!("llama.cpp device probe failed: {}", text.trim()));
    }
    Ok(parse_devices(&text))
}

fn parse_devices(output: &str) -> DeviceInfo {
    let mut backend = None;
    let mut names = Vec::new();
    for line in output.lines().map(str::trim) {
        let Some((kind, description)) = line.split_once(':') else {
            continue;
        };
        let kind = kind.trim();
        if kind.is_empty()
            || (!kind.eq_ignore_ascii_case("CPU")
                && !kind
                    .chars()
                    .last()
                    .is_some_and(|value| value.is_ascii_digit()))
        {
            continue;
        }
        if backend.is_none() {
            backend = Some(if kind.eq_ignore_ascii_case("CPU") {
                "CPU".to_string()
            } else {
                kind.trim_end_matches(|value: char| value.is_ascii_digit())
                    .to_string()
            });
        }
        let name = description.split(" (").next().unwrap_or(description).trim();
        if !name.is_empty() {
            names.push(name.to_string());
        }
    }
    DeviceInfo {
        backend,
        names: (!names.is_empty()).then(|| names.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_devices;

    #[test]
    fn parses_backend_and_multiple_gpu_names() {
        let devices = parse_devices(
            "Available devices:\n  Vulkan0: AMD Radeon RX 7800 XT (16368 MiB, 15408 MiB free)\n  Vulkan1: AMD Radeon(TM) Graphics (8192 MiB, 7500 MiB free)",
        );
        assert_eq!(devices.backend.as_deref(), Some("Vulkan"));
        assert_eq!(
            devices.names.as_deref(),
            Some("AMD Radeon RX 7800 XT, AMD Radeon(TM) Graphics")
        );
    }
}
