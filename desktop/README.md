# Oreboot Desktop

The canonical desktop implementation is native code under `desktop/src/`,
`desktop/cpp/`, and `desktop/c/`. There is no HTML desktop runtime or
browser-based desktop demo.

## Native implementation

- `src/shell.c3`: desktop/window state and shell actions.
- `src/theme.c3`: native desktop geometry and palette, including the
  full-width 64-pixel Dock.
- `src/native_renderer.c3`: clipped 32-bit framebuffer drawing for layered windows,
  title controls, resize grips, the full-width Dock and launcher panel.
- `cpp/window_manager.cpp`: C++ window lifecycle and focus management.
- `include/oreboot/ui_abi.h` and `c/ui_abi.c`: shared C ABI.

The Dock spans the bottom edge, keeps the launcher on the left, places app
icons in the center, and reserves the right side for system indicators. These
are currently static native-renderer elements; app launching and live system
status require the future process and device services.

## Native demos and checks

See `desktop/demo/` for C3 framebuffer and C++ window-manager smoke demos.
CI pins C3 compiler v0.8.7, compiles and runs the C3 renderer demo, and
compiles and runs the C++ demo with strict warnings. The C3 demo checks Dock geometry, framebuffer bounds, launcher input, window
dragging, resizing and title-bar controls.

## Current limitations

These are native components and host-side demos, not yet a bootable desktop
session. Oreboot still needs a working UEFI-to-kernel handoff, framebuffer
discovery/mapping, input drivers, process management, a native application
lifecycle and a compositor/service boundary. The C3 module must be integrated
into that native boot path before it can appear on real hardware or in QEMU.

No browser engine or HTML runtime is required by this native rendering path.
