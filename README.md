# DeskApp

A cross-platform desktop application that manages monitor brightness, per-application audio levels, battery health reporting, and RAM health/monitoring.

Built with **Tauri v2**, **React + TypeScript**, and **Tailwind CSS**.

## Prerequisites

To build and run this application, your system needs the following installed:

1. **Node.js** (v18+) and `npm`
2. **Rust** Toolchain (`rustup`, `cargo`)
3. **OS-Specific Build Tools:**
   - **Windows**: Microsoft Visual Studio C++ Build Tools (Install via `rustup-init.exe` prompt option 1, or download manually).
   - **macOS**: Xcode Command Line Tools (`xcode-select --install`).
   - **Linux**: `libwebkit2gtk-4.1-dev`, `build-essential`, `curl`, `wget`, `file`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`.

## Setup & Installation

Clone the repository and install the frontend dependencies:

```bash
cd deskApp
npm install
```

## Running the Application

To launch the application in development mode (which provides hot-module reloading for the React frontend and auto-recompilation for the Rust backend):

```bash
npm run tauri dev
```

_Note: The first time you run this command, `cargo` will download and compile all the necessary Rust crates. This may take a few minutes._

## Building for Production

To compile the application into a standalone executable/installer for your current operating system:

```bash
npm run tauri build
```

The resulting binaries will be located in `src-tauri/target/release/bundle/`.

- On Windows, this creates `.msi` and `.exe` installers.
- On macOS, this creates `.dmg` and `.app` bundles.
- On Linux, this creates `.deb` and `.AppImage` files.

## Project Structure

- `/src`: Contains the React + TypeScript frontend codebase (Tailwind integrated).
- `/src-tauri/src`: Contains the Rust native backend.
  - `brightness.rs`: Monitor brightness controls.
  - `battery.rs`: Battery health queries.
  - `ram.rs`: Sysinfo-based memory monitoring.
  - `audio.rs`: Per-app volume management APIs.
- `architecture_plan.md`: Details the module breakdown and cross-platform native API strategies.
- `task_checklist.md`: The implementation roadmap and progress.
