# Oreboot

**An experimental, open-source operating system project for x86_64.**

Oreboot aims to grow from a small custom kernel into a complete desktop operating system, with a consistent system interface, developer tools, and a pixel-inspired desktop experience.

> **Project status:** very early development. Oreboot does not yet boot or run third-party applications.

## Vision

- A custom kernel written primarily in Rust.
- UEFI boot on x86_64 hardware and virtual machines.
- A clear, documented system-call and userspace interface.
- A custom C3 desktop shell and core system applications.
- Compatibility work, explored incrementally:
  - Linux: Linux-compatible executable and syscall support.
  - Windows: PE/Win32 compatibility layers.
  - macOS: research into Mach-O and Darwin interfaces, subject to technical and licensing constraints.

Compatibility with these operating systems is a long-term research goal, not a current feature. Running an application's file format alone is not enough; its APIs, libraries, services, graphics and system behavior must also be supported.

## Repository layout

```text
oreboot/
├── .cargo/
│   └── config.toml
├── docs/
│   └── ROADMAP.md
├── kernel/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── .gitignore
├── Cargo.toml
├── LICENSE
└── README.md
```

## Development

Prerequisites:
- Rust toolchain (stable)
- rust-src component
- A host with Rust's `x86_64-unknown-none` target available

Install the target:

```sh
rustup target add x86_64-unknown-none
```

Check the kernel crate:

```sh
cargo check -p oreboot-kernel
```

This first milestone is only a compile-checkable `no_std` kernel foundation. A bootloader, linker setup, executable kernel image, drivers and emulator boot test still need to be added.

## Contributing

Issues and pull requests are welcome. Please keep changes small, explain hardware assumptions, and include reproducible test steps.

## License

Apache-2.0. See [LICENSE](LICENSE).
