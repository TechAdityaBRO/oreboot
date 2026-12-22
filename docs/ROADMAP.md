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
- [ ] Define the UEFI-to-kernel boot information contract.
- [ ] Add kernel image build and UEFI LoadImage/StartImage or handoff path.
- [ ] Enter the kernel in a known CPU state.
- [ ] Print a boot banner to framebuffer or serial.
- [ ] Boot in QEMU and document the exact command.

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

## Phase 4 — native C3 desktop
- [x] Define C3 desktop state and window operations.
- [x] Add a caller-owned framebuffer renderer foundation in C3.
- [x] Add normalized input-event handling at the desktop boundary.
- [ ] Pin the C3 compiler and add native desktop compile/test CI.
- [ ] Connect framebuffer discovery and mapping to the native renderer.
- [ ] Connect keyboard and pointer drivers to normalized desktop events.
- [ ] Add text/font rendering, damage tracking and cursor rendering.
- [ ] Add a native compositor loop and window-surface protocol.
- [ ] Add shell, taskbar, launcher, settings and file manager as native components.
- [ ] Launch native applications through the process service.

## Phase 5 — compatibility research
- [x] Define separate Linux, Windows and macOS compatibility tracks.
- [x] Add initial bounded ELF64, PE32+ and Mach-O64 header recognition.
- [ ] Add adversarial parser tests and fuzzing.
- [ ] Linux: ELF loading, Linux syscall ABI and userspace libraries.
- [ ] Windows: PE loading, imports/relocations and selected Win32 APIs.
- [ ] macOS: Mach-O loading and selected Darwin APIs feasibility work.
- [ ] Build compatibility test suites from legally usable fixtures.

Full compatibility is not guaranteed. Header recognition is not application compatibility.
