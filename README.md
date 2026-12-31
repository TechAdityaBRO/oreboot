# ✨ Oreboot

**An experimental, open-source x86_64 operating system — independent, lightweight, and Windows-inspired.**

> 🧪 **Status:** early development. Oreboot is not yet a complete bootable desktop OS and does not run third-party applications.

<div align="center">

**Own the system. Keep it fast. Make it yours.**

</div>

## 🚀 Vision

Oreboot aims to combine a compact operating-system core with a polished, familiar desktop:

- 🧠 A small x86_64 kernel with clear C, Zig and Assembly boundaries.
- 🖥️ An original Fluent-inspired desktop, Dock/taskbar, compositor and native applications.
- 📁 **Oreboot Explorer** — a native file manager with familiar `C:\\`, `D:\\` and removable-volume views, backed by a real VFS and filesystem drivers.
- 🎮 A layered graphics stack: software rendering first, GPU acceleration next, and a Direct3D compatibility path as a long-term goal.
- 🧰 Optional .NET/C# application support after the userspace ABI and runtime foundations exist.
- 🔐 Process isolation, capability-based permissions and signed software/update plans.
- ⚙️ Low idle resource use, quick startup, and animations that adapt to the available hardware.

Windows is a design and compatibility reference, not the base OS. Oreboot will use original implementations and only reuse external code when its provenance and licence are verified.

## 🧭 Architecture

- [Language strategy](docs/LANGUAGE-STRATEGY.md)
- [Kernel architecture](docs/KERNEL-ARCHITECTURE.md)
- [Storage, volumes and filesystem architecture](docs/STORAGE-AND-FILESYSTEM.md)
- [Execution stack: CPU, kernel, drivers, services and desktop](docs/EXECUTION-AND-USERSPACE.md)
- [Desktop, Explorer, graphics and .NET plan](docs/DESKTOP-AND-GRAPHICS.md)
- [Windows architecture study](docs/WINDOWS-ARCHITECTURE-STUDY.md)
- [Application compatibility](docs/COMPATIBILITY.md)
- [Reference architecture study](docs/REFERENCE-ARCHITECTURE.md)
- [ReactOS architecture study](docs/REACTOS-ARCHITECTURE-STUDY.md)
- [Boot media and releases](docs/BOOT-MEDIA.md)
- [**Release readiness checklist**](docs/RELEASE-CHECKLIST.md)
- [UEFI boot notes](docs/UEFI-BOOT.md)
- [PGlove native compatibility](docs/P-GLOVE-COMPATIBILITY.md)
- [Roadmap](docs/ROADMAP.md)

## 🔄 LiberNT migration status

Oreboot is evaluating [LiberNT](https://github.com/LiberNT/LiberNT), a ReactOS-derived NT architecture project, as a possible long-term architecture foundation. Migration is deliberately component-by-component and preserves upstream provenance.

| Stage | Component | Snapshot status | Integration status |
|---|---|---|---|
| 01 | UEFI bootloader sources | 10 UEFI source files imported | Not integrated; Rust UEFI path remains active |
| 02 | x86/x86_64 HAL | 75 files imported from `hal/halx86/` | Not integrated; no HAL build or hardware claim |
| 03 | Kernel and memory manager | Under evaluation | Not imported |
| 04 | Drivers and filesystems | Planned for separate review | Not imported |
| 05 | Graphics and desktop | Planned for separate review | Not imported |

Both source snapshots are pinned to LiberNT commit [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66). Original source contents, copyright notices and SPDX identifiers are preserved. The x86 HAL snapshot includes its CMake fragments, ACPI, APIC, generic x86 support, headers, legacy bus support, mini-HAL, PIC and SMP source.

**Important:** these are source imports, not working replacements. The LiberNT build depends on a wider source tree, generated headers, kernel interfaces, libraries and build configuration that are not supplied by these isolated snapshots. Nothing in this migration currently replaces Oreboot's Rust UEFI-to-kernel path, and no bootable-image or physical-hardware support claim follows from the imports. The next step is dependency and licence auditing, followed by a separately reviewed integration design and reproducible build/VM tests.

See [the detailed migration record](docs/LIBERNT-MIGRATION.md), [UEFI source notes](upstream/libernt/bootloader/README.md), and [x86 HAL source notes](upstream/libernt/hal/README.md).

## 🧱 Current repository layout

```text
oreboot/
├── boot/uefi/             # Rust UEFI bring-up foundation (current build path)
├── upstream/libernt/      # pinned, unintegrated upstream source snapshots
├── compat/                # bounded executable metadata inspection
├── desktop/               # early C3/Zig/C++ desktop prototypes
├── kernel/                # staged kernel foundations
├── terminal/              # Rust host-side terminal prototype
└── docs/                  # architecture, design and roadmap
```

## 🧪 Current kernel bring-up

The current branch has a real UEFI-to-kernel linked handoff and a growing memory-management foundation:

- UEFI BootInfo and memory-map metadata are validated in the kernel.
- Only UEFI ConventionalMemory descriptors are admitted to the bounded 4 KiB frame allocator. Loader, boot-services, runtime, ACPI and MMIO regions remain excluded.
- Kernel startup performs a physical-frame allocate/release smoke test without dereferencing an unmapped physical address.
- Early diagnostics are sent to QEMU debugcon and, when detected, COM1 serial.
- Four-level page-table mapping, unmapping and translation algorithms have host-side tests. They are not yet backed by a production physical-page-table store, and Oreboot does not switch CR3 or activate new page tables yet.
- A read-only primary GPT parser validates the header and partition-entry CRCs, LBA bounds and occupied partition entries using caller-owned buffers. It has malformed-image host tests, but no NVMe/AHCI driver connects it to a physical disk yet.

The kernel still halts after early initialization. There is no scheduler, user mode, process isolation, production driver stack or complete desktop. The frame allocator is single-core and has fixed metadata limits. See the [kernel architecture](docs/KERNEL-ARCHITECTURE.md) and [roadmap](docs/ROADMAP.md) for exact boundaries.

## 🎨 Design principles

| Principle | Direction |
|---|---|
| Visual identity | Original Oreboot branding; Fluent-inspired, not a Windows clone |
| Motion | Short, purposeful transitions; reduced-motion and low-power modes |
| Graphics | Software fallback plus optional GPU acceleration |
| Performance | Lazy services, low idle activity, bounded caches and measurable budgets |
| Accessibility | Keyboard navigation, scaling, contrast and reduced motion |
| Security | Least privilege, process isolation and verified package/update paths |

## 🧪 Development

The current UEFI foundation still uses Rust while the kernel language migration is staged:

```sh
rustup target add x86_64-unknown-none x86_64-unknown-uefi
cargo check -p oreboot-uefi --target x86_64-unknown-uefi
cargo check --workspace
cargo test -p oreboot-loader-core
cargo test -p oreboot-kernel --target x86_64-unknown-linux-gnu
cargo test --manifest-path terminal/Cargo.toml
```

The existing prototypes are not proof of a finished kernel, compositor, .NET runtime, Direct3D implementation, or Windows application compatibility.

## 🤝 Contributing and licensing

Keep changes small, document assumptions, add reproducible tests, and verify the provenance and licence of every external dependency. The repository's original Oreboot code remains under Apache-2.0. The newly imported upstream snapshot contains files with their own GPL-3.0-or-later and GPL-2.0-or-later SPDX identifiers; their original notices are preserved. Do not assume every file in the repository has the same licence. Review each upstream file and its dependencies before copying, modifying, linking or redistributing it. See `upstream/libernt/bootloader/README.md` and `upstream/libernt/COPYING` for the first import's provenance and licence details.

## 📜 Licence

Apache-2.0. See [LICENSE](LICENSE).
