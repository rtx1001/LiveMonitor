# Changelog

## 1.0.2

- Added Intel CPU Package Temperature through the optional signed PawnIO driver.
- Added per-SSD temperature and read/write speeds through native Windows APIs; HDDs are excluded.
- Added CPU sensor source/error details and SSD readings to settings diagnostics.
- Arranged CPU, RAM, GPU, SSD, and Network in one horizontal row; Network remains last vertically.
- Added hardware/SSD separators and improved rounded-corner strokes.
- Replaced Layout, Always On Top, and Lock Position submenus with direct checked toggles on the widget and all tray icons.
- Kept widget height adaptive to content, with SSD temperatures sampled every 10 seconds.
- Included the signed IntelMSR module from PawnIO.Modules 0.2.12 with its third-party license.

## 1.0.1

- Fixed network speed readings to account for actual time between samples.
- Made vertical widget height follow visible sensor rows without unused bottom space.
- Preserved actual widget dimensions when saving layout bounds.
- Added settings diagnostics showing hardware identity, sensor availability, and reading sources.
- Added scrolling in settings to keep diagnostics and controls accessible.
- Updated the settings window title to show version 1.0.1.

## 1.0.0

- Added horizontal and vertical widget layouts.
- Added saved positions per layout.
- Added Lock Position controls in the tray right-click menu.
- Added Always On Top on/off controls in the tray right-click menu.
- Added settings window version label.
- Added adaptive hardware naming for different PCs.
- Added delayed hardware identity refresh after startup.
- Improved startup by hiding the widget until the renderer is ready.
- Built portable Windows release executable.
