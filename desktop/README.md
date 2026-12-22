# Oreboot Desktop

The canonical desktop implementation is the native C3 shell and software
framebuffer renderer under `desktop/src/`. The HTML demo under
`desktop/demo/` is retained only as a historical interaction mock-up; it is
not the desktop runtime, compositor, or source of truth.

## Native implementation

- `shell.c3`: desktop/window state and shell actions.
- `theme.c3`: native desktop geometry and palette.
- `native_renderer.c3`: clipped 32-bit framebuffer drawing for the desktop,
  application windows, taskbar and Start panel.
- `desktop_handle_input`: consumes normalized pointer/Start-button events
  supplied by a future Oreboot input service.

The renderer writes only to a framebuffer supplied by its caller. It does not
perform hardware I/O, allocate memory, access kernel-private state, or pretend
that input drivers already exist.

## Current limitations

This is a native C3 desktop-rendering foundation, not yet a bootable desktop
session. Oreboot still needs a working UEFI-to-kernel handoff, framebuffer
discovery/mapping, input drivers, process management, a native application
lifecycle and a compositor/service boundary. The C3 module must be integrated
and compiled as part of that native boot path before it can appear on real
hardware or in QEMU.

No browser engine or HTML runtime is required by this native rendering path.
