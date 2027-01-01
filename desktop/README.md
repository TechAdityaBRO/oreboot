# Oreboot Desktop

The canonical desktop implementation is native code under desktop/src,
desktop/cpp and desktop/c. There is no HTML desktop runtime or browser demo.

## Native implementation
- src/shell.c3: desktop/window state and shell actions.
- src/theme.c3: native desktop geometry and palette.
- src/native_renderer.c3: clipped framebuffer drawing for windows, centered taskbar, launcher, search affordance and system tray.
- src/controls.c3: allocation-free button, card and separator primitives with normalized pointer states.
- cpp/window_manager.cpp: C++ window lifecycle and focus management.
- include/oreboot/ui_abi.h and c/ui_abi.c: shared C ABI.
- ../SystemApps/Productivity/Calculator: native C++20 calculator core.

## Native demos and checks
CI pins C3 compiler v0.8.7, compiles and runs the C3 renderer demo, and
compiles and runs the C++ window-manager and Calculator demo with strict
warnings. The C3 demo checks taskbar geometry, centered Start/search hit targets, taskbar app minimize/restore, framebuffer bounds, window dragging, resizing and title-bar controls. A second C3 demo checks button hover/press/release, disabled-state handling and control painting. The C++ demo checks window
lifecycle and calculator input, arithmetic, chaining and error handling.

## Current limitations
These are native components and host-side demos, not yet a bootable desktop
session. Oreboot still needs framebuffer mapping, input drivers, process
management, a native application lifecycle and a compositor/service boundary.
The Calculator core is compiled and tested as native C++20 code, but it is
not yet a launchable app window. No browser engine or HTML runtime is needed
by this native rendering path.
