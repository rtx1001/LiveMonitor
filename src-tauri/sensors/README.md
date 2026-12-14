# Optional CPU sensor backend

IntelMSR.bin is the unmodified signed module from namazso/PawnIO.Modules 0.2.12
(https://github.com/namazso/PawnIO.Modules/releases/tag/0.2.12).
Copyright (C) 2025 namazso. Licensed under LGPL-2.1-or-later; see COPYING.
Corresponding module source: https://github.com/namazso/PawnIO.Modules/tree/0.2.12
The module is embedded in the application; rebuild the application with a replacement
module at this path to use a modified version. The official PawnIO driver requires
appropriately signed modules.

Install the official signed PawnIO distribution from https://pawnio.eu/ separately.
Live Monitor dynamically loads its installed PawnIOLib.dll. The driver and library
are not redistributed with this application. Restart Live Monitor after installing
PawnIO. Depending on the device permissions, running Live Monitor as administrator
may be necessary. Diagnostics reports initialization errors.

The current backend supports Intel x64 CPUs advertising package thermal monitoring.
It only invokes ioctl_read_msr for IA32_TEMPERATURE_TARGET (0x1A2) and
IA32_PACKAGE_THERM_STATUS (0x1B1). There is no CPU setting/write operation.
AMD and multiple CPU packages are not yet supported by this backend.

SSD readings use Windows storage property queries and disk performance counters.
Only disks positively reporting no seek penalty are included. Unknown storage and
rotating disks are excluded. Access and telemetry support depend on the storage
driver; unavailable readings are never converted into fabricated zero temperatures.
