pub mod audio;
pub mod battery;
pub mod brightness;
pub mod ram;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            brightness::get_brightness,
            brightness::set_brightness,
            battery::get_battery_info,
            ram::get_ram_info,
            audio::get_audio_sessions,
            audio::set_audio_volume
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
