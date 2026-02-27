use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AudioSession {
    pub process_id: u32,
    pub name: String,
    pub volume: f32,
    pub mute: bool,
}

#[tauri::command]
pub fn get_audio_sessions() -> Result<Vec<AudioSession>, String> {
    // For MVP, we will use a PowerShell script or a dummy implementation to avoid the extreme 
    // boilerplate of unsafe COM CoreAudio interaction in standard Rust without a helper crate.
    // In a real app we'd use `windows` crate to call: 
    // IMMDeviceEnumerator -> GetDefaultAudioEndpoint -> Activate IAudioSessionManager2 -> GetSessionEnumerator
    
    // Instead of failing, let's return a dummy list to allow UI development, 
    // or call a known CLI if available.
    let dummy = vec![
        AudioSession { process_id: 1000, name: "System Sounds".to_string(), volume: 1.0, mute: false },
        AudioSession { process_id: 1004, name: "Browser".to_string(), volume: 0.8, mute: false },
        AudioSession { process_id: 2048, name: "MusicPlayer".to_string(), volume: 0.5, mute: false },
    ];
    Ok(dummy)
}

#[tauri::command]
pub fn set_audio_volume(process_id: u32, volume: f32) -> Result<(), String> {
    // Stub for MVP. Will complete via COM later if needed
    println!("Set volume of {} to {}", process_id, volume);
    Ok(())
}
