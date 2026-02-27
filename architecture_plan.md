# DeskApp Application Plan

Based on the requirements in `requirements.md`, we will build a cross-platform desktop application using **Tauri** with a React + TypeScript frontend. Tauri is ideal here because it inherently requires a small native helper (Rust) for low-level system tasks, satisfying your requirements perfectly while keeping bundle size and memory usage lower than Electron.

## Architecture

We utilized **Tauri v2** with **React (Vite) + TypeScript** and **Tailwind CSS**.
Tauri fundamentally meets your 'Electron + Native Helper' requirement because it uses a Rust backend process internally instead of Node.js. All privileged or OS-level tasks run natively in Rust, exposing safe, asynchronous endpoints into the React UI over lightweight IPC.

### Module Breakdown

- **`brightness.rs`**: Uses the `wmi` crate to query `WmiMonitorBrightness` and modify it via PowerShell.
- **`battery.rs`**: Uses WMI to read `Win32_Battery`. Reports percentage, capacity, and charge state.
- **`ram.rs`**: Fast, lightweight query using the `sysinfo` crate to pull hardware metrics without polling limits.
- **`audio.rs`**: Stubs provided for getting and setting per-app volumes. For a production implementation, the `windows` crate would be used to invoke `IMMDeviceEnumerator` and `IAudioSessionManager2`.

### Security & UX

- **Elevation**: The app does not run as admin by default. Most WMI read calls (`Win32_Battery`, `WmiMonitorBrightness`) work under standard user privileges. Modifying brightness on local panels and querying sysinfo also works without elevation.
- **Privacy**: No telemetry is collected. The only process enumeration explicitly used is for volume mapping (AudioSessions).

## Extending to other OSes (macOS/Linux)

Currently, `brightness.rs` and `battery.rs` utilize Windows-only WMI calls.
To extend these to macOS/Linux, wrap the function blocks in `#[cfg(target_os = "windows")]` and provide parallel functions using `#[cfg(target_os = "macos")]` (querying `sysctl` or IOKit) and `#[cfg(target_os = "linux")]` (reading `/sys/class/power_supply/*`).
