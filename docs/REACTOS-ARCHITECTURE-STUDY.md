# 🧱 Architecture notes inspired by ReactOS

Oreboot is an independent implementation. ReactOS is GPL-2.0; do not copy its source into Oreboot without a deliberate licence and distribution review.

## What to study

ReactOS documents an NT-style design with a kernel/Executive, hardware abstraction, device drivers, services, user-mode APIs and a shell. Its Explorer-like shell process demonstrates a useful separation: desktop, taskbar and file browsing are user-mode responsibilities, not kernel features.

## Proposed Oreboot layers

| Layer | Responsibility | Current state |
|---|---|---|
| Firmware | UEFI entry and boot handoff | Early foundation |
| HAL/platform | CPU, interrupts, timers and platform interfaces | Planned/partial prototypes |
| Kernel | Memory, scheduler, IPC, syscalls and isolation | Early ABI foundations |
| Drivers | Storage, input, display, network and buses | Planned |
| Services | Filesystem, device manager and process lifecycle | Planned |
| Graphics | Compositor, window protocol and renderer | Early renderer prototype only |
| Desktop shell | Dock/taskbar, launcher, notifications and Explorer | Planned/native foundations |
| Compatibility | PE/Win32 and Direct3D adapters | Research/planned |

## Oreboot Explorer

The target is an original native shell process inspired by the role of `explorer.exe`. It may host desktop surfaces, Dock/taskbar, launcher and notification area, while also providing file browsing. Keep shell components modular so a crash in the file browser does not require the kernel to restart.

## Direct3D and .NET are user-space concerns

Direct3D compatibility belongs in a user-mode graphics translation layer over Oreboot's graphics services. .NET belongs in an optional managed application runtime. Neither should be a dependency of the kernel.

## Implementation rules

1. Kernel code must not depend on shell code.
2. Drivers expose documented interfaces.
3. Services enforce user-facing policy with least privilege.
4. Every ABI has version, ownership, errors and tests.
5. Use clean-room implementation unless code reuse has an approved licence path.
