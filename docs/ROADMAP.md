# Oreboot roadmap

Oreboot is experimental. Each milestone should be independently reviewable and tested before the next one begins.

## Phase 0 — repository foundation
- [x] Document the project scope and limitations.
- [x] Add a Rust workspace and a `no_std` kernel crate.
- [x] Set the initial target to x86_64 bare metal.
- [ ] Add formatting, lint and build checks in CI.

## Phase 1 — bootable kernel
- [ ] Select and pin a UEFI boot protocol/bootloader.
- [ ] Add a linker script and kernel image build.
- [ ] Enter the kernel in a known CPU state.
- [ ] Print a boot banner to a framebuffer or serial console.
- [ ] Boot in QEMU and document the exact command.

## Phase 2 — kernel essentials
- [ ] Physical and virtual memory management.
- [ ] Interrupt descriptor table and exception reporting.
- [ ] Timer and basic scheduler.
- [ ] Kernel heap allocator.
- [ ] Serial and framebuffer output.

## Phase 3 — userspace
- [ ] Define a stable syscall ABI.
- [ ] Add process and address-space management.
- [ ] Add an executable loader and a minimal init process.
- [ ] Build core filesystem and device interfaces.

## Phase 4 — desktop
- [ ] Windowing and input foundations.
- [ ] Oreboot shell, settings and file manager.
- [ ] Application packaging and developer tools.

## Phase 5 — compatibility research
- [ ] Linux executable and syscall compatibility research.
- [ ] Windows PE and Win32 compatibility research.
- [ ] macOS Mach-O and Darwin compatibility feasibility research.

Full compatibility is not guaranteed. Each compatibility target requires substantial independent engineering and may have legal, API, hardware or licensing limitations.
