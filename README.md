# Live Monitor

Live Monitor is a lightweight Windows desktop hardware monitor widget built with Tauri.

It shows CPU, RAM, GPU, VRAM, fan, power, and network information in a compact transparent widget with horizontal and vertical layouts.

## Features

- Compact transparent always-on-desktop widget
- Horizontal and vertical layouts with saved positions per layout
- Lock Position option in the tray right-click menu
- Always On Top on/off controls
- GPU tray icons for temperature, load, VRAM, and power
- Adaptive CPU/GPU names for different PCs
- Settings window with accent color, opacity, tray icon, and layout controls
- Intel CPU Package Temperature with the optional PawnIO driver
- Per-SSD temperature and read/write speeds; HDDs are excluded
- Direct checked toggles for Vertical Layout, Always On Top, and Lock Position on the widget and tray menus

## Requirements

- Windows 10 or Windows 11
- Microsoft WebView2 Runtime
- NVIDIA GPU metrics use NVML or `nvidia-smi` when available
- Non-NVIDIA GPU names fall back to Windows `Win32_VideoController`

Most Windows 10/11 systems already include WebView2. If a target machine does not, install the Microsoft Edge WebView2 Runtime.

CPU temperature requires the official signed [PawnIO](https://pawnio.eu/) driver to be installed separately. Restart Live Monitor after installation. If Diagnostics reports access denied, running Live Monitor as administrator may be necessary. The current CPU temperature backend supports Intel x64 processors with package thermal monitoring, not AMD processors. Live Monitor only reads CPU temperature registers and does not change CPU settings.

SSD monitoring uses Windows storage queries and performance counters, without PawnIO or an external monitor app. Availability depends on permissions, the drive, and its storage driver. Unavailable readings are not fabricated. See [CPU backend and third-party license](src-tauri/sensors/README.md).

## Download / Test Build

The portable test build is generated at:

```text
dist/Live_Monitor_v1.0.2_Portable.exe
```

For GitHub, prefer uploading the `.exe` as a Release asset instead of committing it to the repository.

## Development

Install dependencies:

```powershell
npm install
```

Run in development:

```powershell
npm run dev
```

Build the portable release executable:

```powershell
npm run build:release
```

The release binary is produced at:

```text
src-tauri/target/release/app.exe
```

You can copy/rename it to:

```text
dist/Live_Monitor_v1.0.2_Portable.exe
```

## Version

Current version: `1.0.2`

The settings title bar displays `Settings - Live Monitor v1.0.2`.

## License

ISC

The embedded IntelMSR module is LGPL-2.1-or-later, copyright namazso. Its license and source reference are in `src-tauri/sensors`.
