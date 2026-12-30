# 🗺️ Oreboot roadmap

Oreboot is experimental. A checked item means the repository has an implementation or documented foundation; it does not imply a complete production feature.

## Phase 0 — repository foundation
- [x] Document scope and limitations.
- [x] Add Rust workspace and initial `no_std` kernel crate.
- [x] Set initial target to x86_64 bare metal.
- [x] Add initial subsystem interfaces.
- [x] Add bounded ELF64, PE32+ and Mach-O64 header recognition.
- [ ] Complete formatting, lint and build checks in CI.

## Phase 1 — bootable kernel
- [x] Add initial UEFI entry and linked-kernel handoff foundation.
- [ ] Load a separate kernel image from the EFI System Partition.
- [ ] Freeze and verify kernel entry CPU-state contract.
- [ ] Add deterministic serial/framebuffer boot diagnostics.
- [x] Pass documented QEMU/OVMF linked-handoff and early-memory smoke tests.

## Phase 2 — kernel essentials
- [x] Validate UEFI BootInfo and memory-map descriptors.
- [x] Add bounded 4 KiB physical frame allocation/release from ConventionalMemory only.
- [x] Add host-side memory-map and frame allocator tests.
- [x] Verify allocator initialization and allocate/release in QEMU/OVMF.
- [x] Add COM1 early serial diagnostics with bounded UART polling.
- [x] Add host-tested four-level page-table map/unmap/translation algorithms.
- [x] Detect NX/EFER.NXE, physical-address width and active LA57 state without enabling paging features.
- [ ] Implement a production page-table store backed by safely mapped physical frames.
- [ ] Establish kernel mappings and activate four-level paging through CR3.
- [ ] Enforce NX and W^X permissions in active page tables.
- [ ] Add TLB invalidation and safe page-table reclamation.
- [ ] Add page permissions and isolated address spaces.
- [x] Install fatal CPU exception gates for vectors 0–31 with normalized assembly entry and debugcon/COM1 diagnostics.
- [ ] External IRQ controller, timer delivery, dedicated fault stacks and recoverable interrupt handling.
- [ ] Scheduler, threads and kernel heap.
- [ ] Device model and first virtual hardware drivers.

## Phase 2.5 — storage and filesystems
- [ ] Block-device request interface and device identity.
- [x] Read-only primary GPT parser with header/entry CRC validation, checked LBA bounds, and malformed-image host tests.
- [ ] Backup GPT header recovery and on-disk backup consistency validation.
- [ ] Volume manager with stable volume IDs and removable-media lifecycle.
- [ ] Mount manager mapping volumes to configurable paths such as `C:\\` and `D:\\`.
- [ ] VFS file/directory API shared by Explorer and command line.
- [ ] FAT32 read-only mount, then tested read/write support on disposable images.
- [ ] NTFS metadata parser with fuzz tests and no disk writes.
- [ ] NTFS read-only mount for clean, supported volumes.
- [ ] NTFS write support only after recovery/logging and power-loss correctness gates.

See [Storage, volumes and filesystem architecture](STORAGE-AND-FILESYSTEM.md). Drive letters are userspace aliases; they are not physical disk identities.

## Phase 3 — userspace services
- [x] Add a bounded service registry and lifecycle state machine (metadata only).
- [ ] Stable syscall ABI and IPC.
- [ ] Process management and hardened executable loader.
- [ ] Filesystem, file handles and package trust.
- [ ] Input, display and networking services.
- [ ] Capability-based app permissions.
- [ ] Isolated service processes, service hosting and recovery policies.

## Phase 4 — native desktop
- [x] C3 desktop state/window-operation foundations.
- [x] Caller-owned framebuffer renderer foundation.
- [x] Reject invalid desktop window counts before renderer/input array traversal.
- [x] Clip off-screen rectangles without signed coordinate-addition overflow; validate framebuffer row-offset arithmetic.
- [ ] Discover UEFI Graphics Output Protocol and pass a validated framebuffer descriptor through BootInfo.
- [ ] Map framebuffer memory with appropriate cache attributes before kernel writes.
- [ ] Connect the software renderer to a kernel-owned display service and compositor loop.
- [x] Normalized input-event handling boundary.
- [x] Full-width Dock layout prototype.
- [ ] Native compositor loop and window-surface protocol.
- [ ] Font/text rendering, damage tracking and cursor.
- [ ] Native Explorer file manager.
- [ ] Launcher/search, Settings, Task Manager and notifications.
- [ ] Shell integration: desktop, taskbar/Dock, tray and app switching.

## Phase 5 — graphics and motion
- [ ] Software 2D renderer and reference tests.
- [ ] GPU abstraction and supported driver path.
- [ ] VSync, frame pacing and damage-based redraw.
- [ ] Reduced-motion, low-power and high-contrast modes.
- [ ] Optional blur/transparency only after compositor support.
- [ ] Benchmark CPU, GPU and memory costs of every effect.

## Phase 6 — application runtimes and compatibility
- [x] Add bounded, allocation-free OAR v1 bytecode validation and interpreter core with host tests.
- [ ] Add OAR process host, package loader and capability-mediated host calls after user mode/syscalls/IPC exist.
- [ ] Optional .NET/NativeAOT runtime feasibility study.
- [ ] PE loading and selected Win32 APIs.
- [ ] Direct3D translation research and prototype.
- [ ] Linux ELF/syscall compatibility subset.
- [ ] PGlove native platform backend after OS services stabilize.

## Performance acceptance gates

- No animation may block input or the compositor loop.
- Static desktops should avoid unnecessary redraws.
- Effects must have a low-cost fallback and obey reduced-motion settings.
- Background services should be lazy-started and measurable.
- Publish boot time, idle RAM, CPU wakeups, frame pacing and app launch measurements before calling a build optimized.

## Compatibility and licensing gate

Only reuse code after checking its exact upstream source, licence, dependencies and redistribution obligations. Keep GPL components isolated unless the project deliberately accepts compatible licensing. Prefer clean-room implementations and permissively licensed dependencies.

A milestone is complete only with implementation evidence, tests and a reproducible verification procedure.
