use serde::{Deserialize, Serialize};
use sysinfo::{System, SystemExt};

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RamInfo {
    pub total_memory: u64,
    pub used_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
}

#[tauri::command]
pub fn get_ram_info() -> RamInfo {
    let mut sys = System::new_all();
    // Refresh only memory
    sys.refresh_memory();
    
    RamInfo {
        total_memory: sys.total_memory(),
        used_memory: sys.used_memory(),
        total_swap: sys.total_swap(),
        used_swap: sys.used_swap(),
    }
}
