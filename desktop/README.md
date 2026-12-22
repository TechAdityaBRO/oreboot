# Oreboot Desktop

Oreboot's desktop prototype is an interactive browser preview at `desktop/demo/index.html`.

## Run the preview

Open `desktop/demo/index.html` in a modern browser, or serve the repository root:

```sh
python3 -m http.server 8000
```

Then visit `http://localhost:8000/desktop/demo/`.

## UI prototype features

- Material-inspired component spacing and surface hierarchy with Fluent-style desktop interactions.
- Responsive Start menu with app search, pinned apps, and recent items.
- Centered translucent taskbar with app launchers and a quick-settings panel.
- File Explorer, Settings, Terminal, Notepad, and About demo windows.
- Drag, minimize, maximize, and close window interactions.
- Live date/time, quick toggles, and brightness control preview.

## Architecture and scope

The shell is intended to become a separate user-space desktop component, following the broad separation between shell services and the Explorer-like desktop/taskbar seen in projects such as ReactOS. This prototype is independently implemented and does not copy ReactOS source.

**Important:** This is a browser GUI prototype, not a native Oreboot compositor and not yet running on the kernel. Native framebuffer/input drivers, window management services, process integration, and system APIs remain future milestones.
