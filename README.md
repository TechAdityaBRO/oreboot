# Oreboot

**An experimental, open-source operating system project for x86_64.**

> **Status:** early development. Oreboot does not yet boot or run third-party applications.

## Vision

- A custom kernel architecture based on C, Zig, and small x86_64 Assembly routines.
- A staged UEFI boot path for x86_64 hardware and virtual machines.
- A documented, versioned userspace syscall and service interface.
- A multi-language desktop: C3 shell, Zig utilities, and C++ UI/rendering components.
- A native Rust terminal application.
- Independent Linux, Windows, and macOS application-compatibility research.

Compatibility is a long-term goal, not a current feature. Recognizing an executable format is not the same as loading or running an application: APIs, libraries, syscalls, services, graphics, and system behavior must also be supported.

## Architecture

- [Language architecture](docs/LANGUAGE-STRATEGY.md)
- [Kernel architecture](docs/KERNEL-ARCHITECTURE.md)
- [Windows architecture study](docs/WINDOWS-ARCHITECTURE-STUDY.md)
- [Application compatibility](docs/COMPATIBILITY.md)
- [Reference architecture study](docs/REFERENCE-ARCHITECTURE.md)
- [ReactOS architecture study](docs/REACTOS-ARCHITECTURE-STUDY.md)
- [Boot media and releases](docs/BOOT-MEDIA.md)
- [PGlove native compatibility](docs/P-GLOVE-COMPATIBILITY.md)
- [Roadmap](docs/ROADMAP.md)

## Repository layout

```text
oreboot/
├── boot/uefi/             # existing Rust UEFI bring-up foundation
├── compat/loader-core/    # bounded executable-header inspection
├── compat/pglove-abi/     # experimental app descriptor ABI metadata
├── desktop/               # C3 shell, Zig helpers, C/C++ UI prototypes
├── terminal/              # Rust host-side terminal prototype
├── docs/
└── kernel/                # staged C/Zig/Assembly kernel foundations
```

## Development

The existing UEFI bring-up foundation still uses Rust while the kernel language migration is staged. Install its targets:

```sh
rustup target add x86_64-unknown-none x86_64-unknown-uefi
cargo check -p oreboot-uefi --target x86_64-unknown-uefi
cargo check --workspace
cargo test -p oreboot-loader-core
cargo test --manifest-path terminal/Cargo.toml
```

The UEFI application is an initial firmware-entry proof, not yet a complete bootloader or kernel handoff. The new C, Zig, and Assembly files are starter components and are not yet linked into the boot path.

## Contributing

Keep changes small, document hardware and ABI assumptions, include reproducible test steps, and verify the provenance and license of external dependencies.

## License

Apache-2.0. See [LICENSE](LICENSE).
