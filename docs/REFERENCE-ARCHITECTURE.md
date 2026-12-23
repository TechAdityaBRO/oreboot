# 🏗️ Architecture lessons and reference study

These projects are references for design and engineering practice, not a source of code to copy without licence review.

## Reference projects

### Windows and NT concepts

Use public Microsoft documentation to understand subsystem boundaries, driver models, graphics APIs and desktop behavior. Do not copy proprietary or leaked Windows source.

### ReactOS

ReactOS is a GPL-2.0 Windows-compatible operating-system reimplementation. Study its architecture and compatibility testing. Copying source into Oreboot requires a deliberate licensing decision; clean-room implementation is the default.

### Linux and XNU

Linux demonstrates subsystem ownership, build discipline and review practices. XNU demonstrates a layered hybrid-kernel approach and separation of platform-specific code. Their licences and component-level provenance must be respected.

## Oreboot architecture decisions

Oreboot remains an independent x86_64 OS.

| Layer | Responsibility |
|---|---|
| Firmware | UEFI entry and boot-info handoff |
| Kernel/HAL | CPU setup, memory, interrupts, scheduling, IPC and driver boundary |
| System services | Filesystem, device management, input, network and process lifecycle |
| Graphics | Compositor, software renderer and optional GPU backend |
| Desktop shell | Oreboot Explorer shell, Dock/taskbar, launcher, tray and notifications |
| Applications | Files, Settings, Terminal, Task Manager, developer tools and optional .NET apps |
| Compatibility | PE/Win32 and Direct3D adapters, separately from native Oreboot APIs |

## Graphics and Direct3D

Native graphics should not depend on Windows APIs. Define Oreboot's compositor/window protocol and rendering interface first. Vulkan is a candidate GPU backend where supported; software rendering remains the fallback. A Direct3D compatibility adapter can translate selected D3D interfaces to Oreboot's graphics backend in a later phase.

## .NET

Keep managed runtimes in user space and optional. They must not become a kernel dependency or a mandatory part of the base image. Measure startup, memory and deployment footprint before selecting framework-dependent or NativeAOT models.

## Licensing and provenance

Oreboot is Apache-2.0. Do not copy source files from GPL-2.0 ReactOS or other projects into Oreboot without an explicit licence strategy and attribution. Verify each dependency's actual licence, not only the repository's top-level badge.

## Engineering rules

1. Kernel code never depends on desktop UI.
2. User-mode services own policy wherever practical.
3. Every ABI has versioning, ownership rules, error behavior and tests.
4. Compatibility layers remain isolated behind adapters.
5. Changes stay small, reviewable and tested.
