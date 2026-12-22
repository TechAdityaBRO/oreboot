# Native desktop demos

This directory contains native, compiler-checked demos only:

- `native_demo.c3` compiles the actual C3 shell and framebuffer renderer,
  paints a 640×480 caller-owned framebuffer, and exercises Start input.
- `native_demo.cpp` exercises the C++ window manager against the shared C UI
  ABI.

The old browser-only `index.html` prototype has been removed. These host demos
validate native components; they do not imply that Oreboot has a complete
kernel handoff, hardware framebuffer driver, input drivers, or bootable GUI yet.

Run both demos with the **Native C3 and C++ desktop demos** job in GitHub Actions.
