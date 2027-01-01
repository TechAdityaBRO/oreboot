# Oreboot

<p align="center">
  <img src="assets/oreboot-boot-sequence.svg" alt="Animated Oreboot boot sequence: firmware, bootloader, kernel, hardware, and desktop" width="720">
</p>

<p align="center">
  <strong>An experimental x86_64 operating system, built in the open.</strong><br>
  <a href="#status">Status</a> · <a href="#architecture">Architecture</a> · <a href="#migration">Migration</a> · <a href="#development">Development</a>
</p>

> **Development status:** Oreboot is an early-stage OS project. It is not yet a complete, generally usable desktop operating system. The current kernel halts after early initialization; there is no scheduler, user mode, production driver stack, or complete desktop.

## What Oreboot is building

Oreboot is aiming for an original, lightweight desktop OS with a familiar workflow—not a Windows clone.

- **Kernel:** x86_64 bring-up, validated boot metadata, bounded physical-frame allocation, and staged virtual-memory work.
- **Desktop:** an original Fluent-influenced interface, compositor, taskbar and native applications.
- **Storage:** a real VFS and filesystem drivers, with familiar volume navigation in Oreboot Explorer.
- **Graphics:** a reliable software-rendering path first, followed by optional hardware acceleration.
- **Security:** process isolation, least-privilege capabilities, and verified software/update paths.
- **Performance:** measurable startup and idle budgets, bounded caches, and motion that respects reduced-motion settings.

## Status

| Area | Current state |
|---|---|
| UEFI | Rust UEFI bring-up path is active and has a QEMU handoff test |
| Kernel handoff | UEFI BootInfo and memory-map metadata validation |
| Physical memory | Bounded 4 KiB frame allocator; only ConventionalMemory is admitted |
| Paging | Host-tested page-table algorithms; not yet connected to production page tables or CR3 |
| Storage | Read-only GPT and NTFS boot-sector metadata parsers with host-side malformed-image tests; no physical disk driver or mounted volume |
| LiberNT UEFI and x86 HAL | Source snapshots imported; not integrated |
| LiberNT memory and cache managers | Source snapshots imported; not integrated |
| LiberNT NTFS driver and filesystem library | Source snapshots imported; not integrated |
| Desktop and userspace | Early prototypes and design work; not a complete desktop |

The current kernel performs early initialization and then halts. Imported LiberNT code is retained under `upstream/libernt/` as source snapshots; it is not compiled into the active Oreboot kernel or bootloader. The prototypes do not establish a production scheduler, user-mode execution, process isolation, full hardware support, .NET runtime, Direct3D implementation, or Windows application compatibility.

## System applications

Oreboot's planned desktop application catalogue and upstream integration boundaries are documented in [`SystemApps/`](SystemApps/README.md). These are planned targets, not currently installed or supported applications.

## Architecture

The intended direction is a layered system:

1. UEFI firmware and a boot path that supplies validated boot information.
2. Kernel core, physical/virtual memory, interrupts and scheduling.
3. Hardware abstraction and device drivers.
4. VFS, storage and system services.
5. User-mode runtime, compositor, desktop shell and native applications.

Architecture notes:

- [Kernel architecture](docs/KERNEL-ARCHITECTURE.md)
- [Execution and userspace](docs/EXECUTION-AND-USERSPACE.md)
- [Storage and filesystems](docs/STORAGE-AND-FILESYSTEM.md)
- [Desktop and graphics](docs/DESKTOP-AND-GRAPHICS.md)
- [Language strategy](docs/LANGUAGE-STRATEGY.md)
- [Roadmap](docs/ROADMAP.md)

## LiberNT migration

Oreboot is evaluating [LiberNT](https://github.com/LiberNT/LiberNT) as a possible NT-architecture foundation. Six component source snapshots are now present in the repository, pinned to upstream commit [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66).

| Component | Repository path | Status |
|---|---|---|
| UEFI bootloader | `upstream/libernt/bootloader/uefi/` | Imported; not integrated |
| x86 HAL | `upstream/libernt/hal/halx86/` | Imported; not integrated |
| Cache manager | `upstream/libernt/ntos/cc/` | Imported; not integrated |
| Memory manager | `upstream/libernt/ntos/mm/` | Imported; not integrated |
| NTFS driver | `upstream/libernt/drivers/filesystems/ntfs/` | Imported; not integrated |
| NTFS filesystem library | `upstream/libernt/sdk/lib/fslib/ntfslib_new/` and related helper files | Imported; not integrated |

A merged source import is not a working subsystem. The active boot path remains the Rust UEFI application and Oreboot Rust kernel. The six snapshots are not members of the Cargo workspace and are not built by Oreboot CI. Their upstream dependencies, kernel contracts, build-system assumptions, and licence obligations must be resolved before integration. Oreboot now has a separate native, allocation-free NTFS boot-sector geometry parser in the workspace; it is not the imported LiberNT NTFS library or driver, and it does not mount or read files from a volume. See the [NTFS read-only foundation](docs/NTFS-READ-ONLY-FOUNDATION.md).

See [the migration record](docs/LIBERNT-MIGRATION.md), [the six-component integration boundary and acceptance matrix](docs/LIBERNT-INTEGRATION.md), and [the next migration stages](docs/MIGRATION-NEXT-STAGES.md).

## Development

The current UEFI foundation uses Rust:

```sh
rustup target add x86_64-unknown-none x86_64-unknown-uefi
cargo check -p oreboot-uefi --target x86_64-unknown-uefi
cargo check --workspace
cargo test -p oreboot-loader-core
cargo test -p oreboot-kernel --target x86_64-unknown-linux-gnu
cargo test -p oreboot-ntfs-ro --target x86_64-unknown-linux-gnu
cargo test --manifest-path terminal/Cargo.toml
```

Run these commands in a checkout with the required Rust toolchain and targets installed. A passing host test is not a substitute for a QEMU boot test or physical-hardware validation.

## Contributing and licensing

Keep changes reviewable, add reproducible tests, and document what was—and was not—validated. Oreboot's original code is Apache-2.0. Imported upstream files retain their original copyright notices and file-level SPDX identifiers; do not replace those notices with Oreboot branding. Review each file and its dependencies before modifying, linking or redistributing it.

See [LICENSE](LICENSE) and the upstream provenance notes under `upstream/libernt/`.
