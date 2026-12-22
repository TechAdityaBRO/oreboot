# Oreboot Terminal

The terminal prototype is written in **Rust** and currently runs as a normal host-side program.

## Run

From the repository root:

```sh
cargo run --manifest-path terminal/Cargo.toml
cargo test --manifest-path terminal/Cargo.toml
```

Commands currently supported: `help`, `version`, `echo`, and `exit`.

This prototype deliberately does not execute arbitrary host commands. It is not yet connected to an Oreboot kernel, process service, filesystem, or graphical terminal window. A future native terminal will use a documented user-space service/syscall interface; it will not run with kernel privileges.
