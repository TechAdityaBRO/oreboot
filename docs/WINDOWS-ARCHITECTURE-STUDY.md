# 🪟 Windows architecture study

Windows is a reference for familiar interaction patterns and documented subsystem boundaries. Oreboot remains an independent operating system with original code and branding.

## Source and licence safety

The repository previously discussed as Windows 7 source has insufficient provenance and no clear licence. Oreboot must not copy, build or depend on it. Do not use leaked, scraped or unlicensed proprietary Windows source.

ReactOS is an open-source reimplementation of Windows-compatible interfaces and is GPL-2.0. Its architecture can be studied, but copying code into Oreboot requires a deliberate GPL compatibility and distribution decision. Prefer clean-room implementations and permissively licensed components whose licences are verified.

## Architecture lessons

- Separate kernel mechanisms from user-mode policy and services.
- Keep hardware-specific work behind a HAL/platform boundary.
- Use documented interfaces for memory, processes, I/O, security and graphics.
- Treat the desktop shell as a user-mode process.
- Make application compatibility incremental and testable.

## Oreboot mapping

| Windows concept | Oreboot direction |
|---|---|
| Kernel and executive managers | Small kernel subsystems with versioned interfaces |
| HAL and drivers | x86_64 platform abstraction and isolated driver contracts |
| Win32 API | Future compatibility layer, not the native Oreboot API |
| Direct3D | Long-term API compatibility/translation over Oreboot graphics services |
| `explorer.exe` | Oreboot Explorer shell and file manager, implemented independently |
| .NET | Optional user-mode managed runtime after OS services exist |
| Taskbar, desktop and notifications | Native Oreboot shell services and compositor clients |

## Desktop behavior to learn from

A familiar shell should provide launcher/search, task switching, window snapping, notifications, system tray, desktop shortcuts and file navigation. Oreboot's Dock/taskbar design remains its own: launcher at the left, app icons centered, status/tray at the right.

## What this does not claim

This is an architecture study, not a Windows port. Oreboot does not implement NT kernel semantics, Win32, Direct3D, Windows drivers, .NET runtime support or Windows application execution today.
