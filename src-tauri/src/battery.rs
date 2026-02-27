use serde::{Deserialize, Serialize};
use wmi::{COMLibrary, WMIConnection};

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub percentage: u8,
    pub status: u16,
    pub design_capacity: u32,
    pub full_charge_capacity: u32,
    pub is_charging: bool,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct WmiBattery {
    estimated_charge_remaining: u16,
    battery_status: u16,
    design_capacity: u32,
    full_charge_capacity: u32,
}

#[tauri::command]
pub fn get_battery_info() -> Result<BatteryInfo, String> {
    let com_con = COMLibrary::new().map_err(|e| e.to_string())?;
    let wmi_con = WMIConnection::new(com_con).map_err(|e| e.to_string())?;

    let results: Vec<WmiBattery> = wmi_con
        .raw_query("SELECT EstimatedChargeRemaining, BatteryStatus, DesignCapacity, FullChargeCapacity FROM Win32_Battery")
        .map_err(|e| e.to_string())?;

    if let Some(battery) = results.first() {
        let is_charging = battery.battery_status == 2 || battery.battery_status == 6 || battery.battery_status == 7 || battery.battery_status == 8 || battery.battery_status == 9;
        
        Ok(BatteryInfo {
            percentage: battery.estimated_charge_remaining as u8,
            status: battery.battery_status,
            design_capacity: battery.design_capacity,
            full_charge_capacity: battery.full_charge_capacity,
            is_charging,
        })
    } else {
        Err("No Battery found or device is desktop".to_string())
    }
}
