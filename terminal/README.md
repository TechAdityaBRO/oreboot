# Oreboot Terminal

The terminal prototype is written in **Rust** and currently runs as a normal host-side program. The repository's Cargo configuration defaults to the bare-metal target, so pass a host target explicitly when running this program.

## Run

From the repository root on an x86_64 Linux host:

```sh
cargo run --manifest-path terminal/Cargo.toml --target x86_64-unknown-linux-gnu
cargo test --manifest-path terminal/Cargo.toml --target x86_64-unknown-linux-gnu
```

Commands currently supported: `help`, `version`, `echo`, and `exit`.

This prototype deliberately does not execute arbitrary host commands. It is not yet connected to an Oreboot kernel, process service, filesystem, or graphical terminal window. A future native terminal will use a documented user-space service/syscall interface; it will not run with kernel privileges.
