use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wmi::{COMLibrary, WMIConnection};

#[derive(Serialize, Deserialize, Debug)]
pub struct BrightnessInfo {
    pub current: u8,
    pub levels: u8,
}

#[tauri::command]
pub fn get_brightness() -> Result<BrightnessInfo, String> {
    let com_con = COMLibrary::new().map_err(|e| e.to_string())?;
    let wmi_con = WMIConnection::new(com_con).map_err(|e| e.to_string())?;

    let results: Vec<HashMap<String, wmi::Variant>> = wmi_con
        .raw_query("SELECT CurrentBrightness, Levels FROM WmiMonitorBrightness")
        .map_err(|e| e.to_string())?;

    if let Some(monitor) = results.first() {
        let current = match monitor.get("CurrentBrightness") {
            Some(wmi::Variant::UI1(v)) => *v,
            _ => return Err("Unexpected type for CurrentBrightness".to_string()),
        };
        Ok(BrightnessInfo { current, levels: 100 })
    } else {
        Err("No WmiMonitorBrightness instances found".to_string())
    }
}

#[tauri::command]
pub fn set_brightness(level: u8) -> Result<(), String> {
    let com_con = COMLibrary::new().map_err(|e| e.to_string())?;
    let wmi_con = WMIConnection::new(com_con).map_err(|e| e.to_string())?;

    // Since WmiSetBrightness requires method execution on the instance, we can accomplish it via a PowerShell command 
    // or through the wmi crate method execution if supported. 
    // Because calling WMI methods via the wmi crate is a bit complex, let's use the simplest reliable method on Windows:
    // WmiSetBrightness execution.
    // If wmi crate method execution is hard, an alternative is simply:
    let script = format!(
         "(Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1, {})",
         level
    );
    let output = std::process::Command::new("powershell")
        .arg("-NoProfile")
        .arg("-Command")
        .arg(&script)
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}
