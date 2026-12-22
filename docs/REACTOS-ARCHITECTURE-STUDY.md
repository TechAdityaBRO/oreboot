# Architecture notes inspired by ReactOS

This document records architectural ideas to study and adapt. Oreboot is an independent
implementation: do not copy ReactOS source files or assume its APIs and licenses apply.

## What to learn from ReactOS

ReactOS documents a layered NT-style design with a kernel/Executive, a hardware
abstraction layer, device drivers, system services, user-mode APIs, and a shell.
Its desktop shell is also separated into reusable shell services and an Explorer-like
process that owns the desktop, taskbar, and notification area.

Useful lessons for Oreboot:

- Keep hardware-specific code behind narrow interfaces.
- Separate kernel mechanisms from user-facing policy and services.
- Treat drivers, filesystems, process management, and graphics as explicit subsystems.
- Make the desktop shell a user-mode client of system services, not part of the kernel.
- Define stable, versioned interfaces between layers and test them independently.

## Proposed Oreboot layers

| Layer | Responsibility | Current state |
|---|---|---|
| Firmware boundary | UEFI entry, boot configuration, memory map handoff | Minimal UEFI entry app only |
| HAL and architecture | x86_64 CPU setup, interrupts, timers, platform abstractions | Planned |
| Kernel core | Memory management, scheduler, objects, IPC, syscall boundary | Early ABI foundations only |
| Kernel drivers | Storage, input, display, network, buses | Planned |
| System services | Init, filesystem service, device manager, service lifecycle | Planned |
| Compatibility layer | ELF/Linux, PE/Windows, Mach-O/Darwin research | Header inspection only |
| Desktop shell | Launcher, taskbar, notifications, file UI | Browser prototype only |
| Applications | Terminal, settings, file manager, developer tools | Browser/host prototypes only |

## Implementation rules

1. Kernel code must not depend on desktop UI code.
2. Drivers expose documented interfaces rather than private cross-subsystem calls.
3. User-mode services own policy wherever practical; the kernel provides mechanisms.
4. Every ABI has a version, ownership rules, error model, and tests.
5. Compatibility work stays isolated behind adapters; recognizing a file header is not execution support.
6. Use public documentation and clean-room implementation. ReactOS is GPL-2.0; Oreboot remains Apache-2.0.

## Next real milestones

1. Define the UEFI-to-kernel boot information structure and memory ownership contract.
2. Load a kernel image from the EFI System Partition.
3. Exit UEFI boot services and transfer control to the kernel.
4. Add serial diagnostics and a QEMU boot smoke test.
5. Add physical memory management, exceptions, interrupts, and a timer.
6. Add processes, syscalls, IPC, and user-mode system services.
7. Build the native display/input stack and desktop shell on top of those services.

The release workflow currently packages the UEFI entry application as bootable test media.
It must not be described as a complete or usable operating system until kernel handoff
and the later boot milestones are implemented.
