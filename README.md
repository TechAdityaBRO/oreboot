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
| UEFI | Rust UEFI bring-up path is active |
| Kernel handoff | UEFI BootInfo and memory-map metadata validation |
| Physical memory | Bounded 4 KiB frame allocator; only ConventionalMemory is admitted |
| Paging | Host-tested page-table algorithms; not yet connected to production page tables or CR3 |
| Storage | Read-only GPT parser with host-side malformed-image tests; no physical disk driver connection |
| HAL | LiberNT x86 HAL source snapshot only; not integrated |
| Desktop and userspace | Early prototypes and design work; not a complete desktop |

The current kernel performs early initialization and then halts. The prototypes do not establish a production scheduler, user-mode execution, process isolation, full hardware support, .NET runtime, Direct3D implementation, or Windows application compatibility.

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

Oreboot is evaluating [LiberNT](https://github.com/LiberNT/LiberNT) as a possible NT-architecture foundation. Work is staged and source provenance is retained. The pinned upstream revision is [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66).

| Stage | Scope | Repository status |
|---|---|---|
| 01 | UEFI bootloader | 10 source files imported; not integrated |
| 02 | x86/x86_64 HAL | 75 source files imported; not integrated |
| 03 | Kernel and memory/cache managers | Inventory and dependency audit next; no source import in this stage yet |
| 04 | Drivers and filesystems | Candidate inventory and licence/dependency review next; no source import in this stage yet |
| 05 | Graphics and desktop | Later evaluation |

Stages 01–02 are source snapshots, not working replacements. The existing Rust UEFI/kernel path remains the active Oreboot path. No LiberNT HAL or kernel component is currently built by Oreboot. See [the migration record](docs/LIBERNT-MIGRATION.md) and [the next-two-stage audit plan](docs/MIGRATION-NEXT-STAGES.md).

## Development

The current UEFI foundation uses Rust:

```sh
rustup target add x86_64-unknown-none x86_64-unknown-uefi
cargo check -p oreboot-uefi --target x86_64-unknown-uefi
cargo check --workspace
cargo test -p oreboot-loader-core
cargo test -p oreboot-kernel --target x86_64-unknown-linux-gnu
cargo test --manifest-path terminal/Cargo.toml
```

Run these commands in a checkout with the required Rust toolchain and targets installed. A passing host test is not a substitute for a QEMU boot test or physical-hardware validation.

## Contributing and licensing

Keep changes reviewable, add reproducible tests, and document what was—and was not—validated. Oreboot's original code is Apache-2.0. Imported upstream files retain their original copyright notices and file-level SPDX identifiers; do not replace those notices with Oreboot branding. Review each file and its dependencies before modifying, linking or redistributing it.

See [LICENSE](LICENSE) and the upstream provenance notes under `upstream/libernt/`.
