# Oreboot roadmap

Oreboot is experimental. Each milestone should be independently reviewable and tested before the next one begins.

## Phase 0 — repository foundation
- [x] Document project scope and limitations.
- [x] Add a Rust workspace and a `no_std` kernel crate.
- [x] Set the initial target to x86_64 bare metal.
- [x] Add initial kernel subsystem interface boundaries.
- [x] Add bounded ELF64, PE32+ and Mach-O64 header recognition.
- [ ] Add formatting, lint and build checks in CI.

## Phase 1 — bootable kernel
- [x] Choose native x86_64 UEFI application entry as the initial boot path.
- [x] Add a minimal UEFI firmware entry-point crate.
- [x] Define the versioned UEFI-to-kernel boot information contract.
- [x] Add the first linked-kernel handoff path and ExitBootServices retry.
- [ ] Load a separate kernel image from the EFI System Partition.
- [ ] Define and verify the kernel's required CPU state and entry ABI.
- [ ] Print a boot banner through a framebuffer or serial device.
- [ ] Pass the QEMU/OVMF handoff test and document the exact command.

The linked-kernel handoff is an early control-transfer proof, not a standalone
kernel loader. The QEMU job currently needs its OVMF pflash configuration
verified before this phase can be considered boot-tested.

## Phase 2 — kernel essentials
- [ ] Physical and virtual memory management.
- [ ] Interrupt descriptor table and exception reporting.
- [ ] Timer and basic scheduler.
- [ ] Kernel heap allocator.
- [ ] Serial and framebuffer discovery/mapping.
- [ ] Device model and first virtual hardware drivers.

## Phase 3 — userspace
- [ ] Define and version a stable syscall ABI.
- [ ] Add process and address-space management.
- [ ] Add a complete, hardened executable loader.
- [ ] Add a minimal init process and core services.
- [ ] Build filesystem and IPC interfaces.

## Phase 4 — native desktop
- [x] Define C3 desktop state and window operations.
- [x] Add a caller-owned framebuffer renderer foundation in C3.
- [x] Add normalized input-event handling at the desktop boundary.
- [x] Add a native full-width Dock layout prototype.
- [x] Pin the C3 compiler and add native desktop compile/test CI.
- [ ] Connect framebuffer discovery and mapping to the native renderer.
- [ ] Connect keyboard and pointer drivers to normalized desktop events.
- [ ] Add text/font rendering, damage tracking and cursor rendering.
- [ ] Add a native compositor loop and window-surface protocol.
- [ ] Add launcher, settings and file manager as native components.
- [ ] Launch native applications through the process service.

The Dock prototype is native framebuffer drawing only. Its app icons and
system indicators are placeholders until process and device services exist.

## Phase 5 — compatibility research
- [x] Define separate Linux, Windows and macOS compatibility tracks.
- [x] Add initial bounded ELF64, PE32+ and Mach-O64 header recognition.
- [ ] Add adversarial parser tests and fuzzing.
- [ ] Linux: ELF loading, Linux syscall ABI and userspace libraries.
- [ ] Windows: PE loading, imports/relocations and selected Win32 APIs.
- [ ] macOS: Mach-O loading and selected Darwin APIs feasibility work.
- [ ] Build compatibility test suites from legally usable fixtures.

Full compatibility is not guaranteed. Header recognition is not application compatibility.
