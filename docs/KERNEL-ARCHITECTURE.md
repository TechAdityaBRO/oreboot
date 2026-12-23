# 🧠 Kernel foundation and milestones

## Current implemented pieces

- Early Rust `no_std` kernel/UEFI foundation.
- Minimal UEFI application.
- C kernel ABI version and memory-region validation helpers with host-side tests.
- Zig memory-region/desktop-rectangle utility prototypes.
- Small x86_64 assembly halt routine not yet linked into the boot path.

## ⚠️ Boot status

Oreboot is still experimental and is not yet a complete bootable operating system. The current boot path and its exact handoff behavior must be verified against the implementation and CI before being described as complete.

The next kernel milestone is a reproducible UEFI-to-kernel handoff with a versioned boot-information structure, memory-map ownership rules and framebuffer/serial information. The kernel must validate every field before use.

## Kernel responsibilities

1. Architecture entry, CPU feature policy and platform abstraction.
2. Physical/virtual memory management and page permissions.
3. Interrupts, exceptions and timers.
4. Scheduler, threads and isolated process address spaces.
5. Syscall ABI, handles and IPC.
6. Driver/device interfaces and storage/network foundations.
7. Security primitives, auditing and resource accounting.

## Desktop and graphics are user space

The kernel should provide mechanisms: memory, scheduling, handles, IPC and device access. The compositor, Explorer shell, graphics API translation, .NET runtime and applications belong in user space. GPU drivers may require privileged components, but desktop policy and UI must not run in the kernel.

## Development order

1. Keep host-side C/Rust/Zig prototypes checked by CI.
2. Freeze the boot-info ABI and memory ownership contract.
3. Load a freestanding kernel image from the EFI System Partition.
4. Exit boot services safely and transfer control to the kernel.
5. Add serial diagnostics and a QEMU/OVMF boot smoke test.
6. Implement memory management, paging, interrupts and a timer.
7. Add scheduler, user-mode transition, syscalls and process isolation.
8. Add filesystem, IPC and driver services.
9. Only then build the native compositor, shell and applications.

No milestone is complete without implementation evidence and reproducible tests.
