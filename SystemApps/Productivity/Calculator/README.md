# Oreboot Calculator (native core)

This is the first native application component in Oreboot: a standalone
C++20 integer-calculator state machine.

Implemented: digit input, addition, subtraction, multiplication, exact integer
division, chained operations, clear, backspace, bounded input, checked signed
64-bit arithmetic, and explicit division-by-zero and overflow states.
Non-integral division is rejected rather than silently rounded.

The core has no Windows API, .NET, browser, filesystem or OS-service
dependency. It is compiled and exercised by the repository's native C++ CI
demo.

Boundary: this is real native application logic, but it is not yet a bootable
Oreboot app window. The desktop still lacks a boot-connected compositor, text
renderer, input-device service and user-mode process launcher. Do not describe
it as installed or launchable on the live OS until those interfaces exist.
