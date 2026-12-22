# Oreboot Desktop

The desktop stack is planned around **C3** for the shell, **Zig** utilities, and **C++** rendering/window infrastructure, with a narrow C ABI between components.

## Interactive preview

Open `desktop/demo/index.html` in a modern browser, or serve the repository root:

```sh
python3 -m http.server 8000
```

Visit `http://localhost:8000/desktop/demo/`.

The preview includes an Oreboot pixel-inspired desktop, taskbar, launcher, Files/Terminal/Settings demo windows, drag/minimize/close interactions, responsive layout, and a live clock.

## Current boundary

This is a working browser GUI prototype, **not yet a native Oreboot desktop**. It does not run on the kernel or provide native process execution. A native compositor, framebuffer and input drivers, process model, and window service are still required.

The Zig helper can be tested with:

```sh
zig test desktop/zig/ui_helpers.zig
```
