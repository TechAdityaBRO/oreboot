# Oreboot

**An experimental, open-source operating system project for x86_64.**

> **Status:** early development. Oreboot does not yet boot or run third-party applications.

## Vision

- A custom Rust `no_std` kernel.
- UEFI boot on x86_64 hardware and virtual machines.
- A documented, versioned userspace syscall interface.
- A multi-language userspace: C3 desktop shell, selected Swift and C++ UI components, and a Python-powered terminal environment.
- Independent Linux, Windows and macOS application-compatibility research.

Compatibility is a long-term goal, not a current feature. Recognizing an executable format is not the same as loading or running an application: APIs, libraries, syscalls, services, graphics and system behavior must also be supported.

## Architecture

- [Kernel architecture](docs/KERNEL-ARCHITECTURE.md)
- [Windows architecture study](docs/WINDOWS-ARCHITECTURE-STUDY.md)
- [Language and desktop architecture](docs/LANGUAGE-STRATEGY.md)
- [Application compatibility](docs/COMPATIBILITY.md)
- [Reference architecture study](docs/REFERENCE-ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)

## Repository layout

```text
oreboot/
├── boot/uefi/             # x86_64 UEFI application entry point
├── compat/loader-core/    # bounded executable-header inspection
├── desktop/               # C3 shell and multi-language UI foundations
├── terminal/              # planned Python-powered user terminal
├── docs/
├── kernel/                # Rust no_std kernel foundation
└── Cargo.toml
```

## Development

Install the required Rust targets:

```sh
rustup target add x86_64-unknown-none x86_64-unknown-uefi
```

Check the UEFI entry-point crate:

```sh
cargo check -p oreboot-uefi --target x86_64-unknown-uefi
```

The UEFI application is an initial firmware-entry proof, not yet a complete bootloader or kernel handoff.

Check the Rust workspace:

```sh
cargo check --workspace
```

Run host-side executable-header tests:

```sh
cargo test -p oreboot-loader-core
```

The kernel is still a compile-checkable library foundation. A bootloader, linker setup, executable kernel image, drivers and emulator boot test remain future work. The compatibility crate inspects a small subset of executable headers only; it does not load or execute applications.

## Contributing

Keep changes small, document hardware and ABI assumptions, include reproducible test steps, and verify the provenance and license of external dependencies.

## License

Apache-2.0. See [LICENSE](LICENSE).
