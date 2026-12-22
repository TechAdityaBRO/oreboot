# Oreboot Desktop

The Oreboot desktop is being developed in **C3**. It takes inspiration from the familiar desktop workflow of Windows while using original Oreboot styling and assets.

## First UI milestone

- Desktop workspace and wallpaper surface
- Bottom taskbar with an Oreboot launcher, pinned apps and system tray
- Start menu state and app list model
- Window state with title bar, focus, minimize, maximize and close actions
- A small theme and layout model designed for a future framebuffer renderer

## Architecture

The desktop is userspace software. It will communicate with the kernel through a documented Oreboot system interface once process, input, graphics and IPC facilities exist. The current C3 code is a portable UI-state foundation; it does **not** draw pixels or run as a desktop on bare metal yet.

The renderer should eventually consume the layout/theme data and draw into a graphics surface supplied by the Oreboot graphics service. Input events will update the desktop state.

## C3 development

Install the C3 compiler (c3c) and consult the [official C3 documentation](https://c3-lang.org/).

The C3 compiler and target runtime are not wired into repository CI yet. Do not treat this initial source foundation as a tested executable.
