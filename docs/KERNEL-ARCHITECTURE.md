# Kernel architecture

Oreboot uses a small Rust `no_std` kernel with explicit subsystem boundaries.
This follows general engineering lessons from Linux's modular subsystem
organization and XNU's separation of architecture, bootstrap, drivers,
syscalls and policy. It does not copy their implementation code.

## Current source boundaries

- `arch`: CPU and platform-specific details.
- `memory`: physical/virtual address and page-region types.
- `process`: process identity, address-space identity and lifecycle model.
- `driver`: device descriptors and device classes.
- `fs`: filesystem-facing handle and node types.
- `syscall`: versioned syscall identifiers.

These are interface foundations only. There is no boot entry, allocator,
page-table manager, interrupt handler, scheduler, VFS, driver manager or
syscall dispatcher yet.

## Design rules

1. Keep architecture-specific code behind narrow interfaces.
2. Keep device access in kernel drivers or isolated services.
3. Treat userspace pointers as untrusted and validate them at syscall entry.
4. Use stable IDs and versioned interfaces at process and syscall boundaries.
5. Avoid allocation in early boot paths until an allocator is initialized.
6. Test invalid inputs and failure paths as well as normal behavior.
7. Do not mark a subsystem complete until implementation and test evidence
   exist.

## Near-term sequence

1. UEFI boot protocol and reproducible QEMU boot.
2. Serial diagnostics and memory-map handoff.
3. Physical page allocator and x86_64 page-table management.
4. Exceptions, interrupt controllers and timer.
5. Scheduler, process isolation and kernel/user transition.
6. Versioned syscall dispatch, VFS and device model.
