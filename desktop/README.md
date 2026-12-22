# Oreboot Desktop

The Oreboot desktop is a multi-language user-space environment. **C3** remains the primary shell language and owns the desktop experience.

## Language responsibilities

- **C3:** shell, taskbar, launcher, desktop state and first-party shell interactions.
- **C++:** selected UI infrastructure and performance-sensitive components behind a small stable interface.
- **Swift:** selected optional UI components once a compatible runtime/toolchain is validated for Oreboot. SwiftUI itself is an Apple framework and is not assumed to exist on Oreboot.
- **Rust:** kernel and selected system services, not desktop widget implementation.

All UI components use a language-neutral window, compositor and event service contract. UI code does not reach into kernel-private data structures.

## Current status

The existing C3 source is a portable UI-state foundation. It does **not** yet draw pixels or run as a desktop on bare metal. C++, Swift, and the shared UI service API are architecture directions, not implemented runtime integrations.

## C3 development

Install the C3 compiler (c3c) and consult the [official C3 documentation](https://c3-lang.org/).

The C3 compiler and target runtime are not wired into repository CI yet. Do not treat this initial source foundation as a tested executable.

See [Language and desktop architecture](../docs/LANGUAGE-STRATEGY.md).
