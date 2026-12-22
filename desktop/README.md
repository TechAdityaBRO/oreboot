# Oreboot Desktop

The desktop is planned as a user-space stack led by **C3**, with **Zig** utilities and **C++** UI/rendering components. Existing C ABI helpers provide a narrow interoperability boundary.

## Language roles

- **C3:** main shell, taskbar, launcher, and desktop experience.
- **Zig:** selected UI utilities and systems components.
- **C++:** rendering, widget infrastructure, and performance-sensitive desktop components.
- **C ABI:** stable, language-neutral boundary for shared data and calls.

## Current status

The repository contains early source prototypes only. The Zig helper is a small rectangle-validation utility; the existing C++ window manager is host-side state logic. There is no compositor, graphics/input driver stack, window IPC service, or bootable desktop yet.

The Zig prototype can be tested with a Zig toolchain using the version-appropriate test command, for example:

```sh
zig test desktop/zig/ui_helpers.zig
```
