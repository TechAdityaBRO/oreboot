# Oreboot Desktop

The Oreboot desktop is a multi-language user-space environment. **C3** remains the primary shell language and owns the desktop experience.

## Source layout

- `src/`: C3 shell and theme foundations.
- `include/oreboot/ui_abi.h`: versioned starter C ABI types shared across UI modules.
- `c/ui_abi.c`: small C implementation of shared ABI validation/version functions.
- `cpp/`: C++ window-manager prototype.
- `swift/`: Swift accent-component prototype using a narrow C-compatible value boundary.

## Language responsibilities

- **C3:** shell, taskbar, launcher, desktop state and first-party shell interactions.
- **C:** shared low-level UI ABI helpers.
- **C++:** selected UI infrastructure and performance-sensitive components behind a small stable interface.
- **Swift:** selected optional UI components once a compatible runtime/toolchain is validated for Oreboot. SwiftUI itself is an Apple framework and is not assumed to exist on Oreboot.
- **Rust:** kernel and selected system services, not desktop widget implementation.

All UI components use a language-neutral window, compositor and event service contract. UI code does not reach into kernel-private data structures.

## Current status and build notes

These are real source-code prototypes, not a working desktop runtime. The C++ window manager is a host-side library prototype; the C ABI helper can be compiled as C; the Swift file exports simple C-callable functions but has not been cross-compiled for an Oreboot target. The C3 shell state does not yet draw pixels or run on bare metal.

Example host checks (from the repository root):

```sh
cc -std=c11 -Wall -Wextra -Werror -Idesktop/include -c desktop/c/ui_abi.c -o /tmp/oreboot-ui-abi.o
c++ -std=c++20 -Wall -Wextra -Werror -Idesktop/include -Idesktop/cpp -c desktop/cpp/window_manager.cpp -o /tmp/oreboot-window-manager.o
swiftc -emit-library desktop/swift/AccentComponent.swift -o /tmp/liboreboot-accent.so
```

The C3 compiler and target runtime are not wired into repository CI yet. Do not treat this initial source foundation as a tested executable.

See [Language and desktop architecture](../docs/LANGUAGE-STRATEGY.md).
