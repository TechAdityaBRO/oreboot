module oreboot::desktop;
import std::io;

// Static storage keeps the 1.2 MiB framebuffer off the limited process stack.
uint[640 * 480] demo_pixels;

// Host-executable smoke demo for the same C3 framebuffer renderer used by the
// native desktop. This is a renderer test, not a claim of a bootable OS session.
fn void main()
{
    Framebuffer fb = {
        .pixels = &demo_pixels[0],
        .width = 640,
        .height = 480,
        .stride_pixels = 640
    };

    DesktopState desktop;
    desktop_init(&desktop, 640, 480);
    if (desktop.dock.width != 640 || desktop.dock.height != 64 || desktop.dock.y != 416)
    {
        io::printn("FAIL: full-width Dock geometry is incorrect");
        return;
    }

    bool created = add_window(&desktop, 1, {
        .x = 72,
        .y = 64,
        .width = 420,
        .height = 280
    });
    if (!created)
    {
        io::printn("FAIL: could not create demo window");
        return;
    }

    paint_desktop(&fb, &desktop);
    if (demo_pixels[0] != 0xFF0B1220)
    {
        io::printn("FAIL: framebuffer background was not painted");
        return;
    }
    if (demo_pixels[416 * 640] != 0xFF30415B)
    {
        io::printn("FAIL: full-width Dock edge was not painted");
        return;
    }

    // The centered Start button is a real hit target.
    Rect start_button = taskbar_start_button_rect(&desktop);
    desktop_handle_input(&desktop, {
        .pointer_x = start_button.x + 20,
        .pointer_y = start_button.y + 20,
        .primary_pressed = true
    });
    if (!desktop.start_menu_open)
    {
        io::printn("FAIL: centered taskbar Start button did not open the menu");
        return;
    }
    desktop_handle_input(&desktop, {
        .pointer_x = start_button.x + 20,
        .pointer_y = start_button.y + 20,
        .primary_pressed = true
    });
    if (desktop.start_menu_open)
    {
        io::printn("FAIL: centered taskbar Start button did not close the menu");
        return;
    }

    // Taskbar app buttons minimize and restore their window.
    Rect app_button = taskbar_app_button_rect(&desktop, 0);
    desktop_handle_input(&desktop, {
        .pointer_x = app_button.x + 18,
        .pointer_y = app_button.y + 18,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.MINIMIZED)
    {
        io::printn("FAIL: taskbar app button did not minimize the focused window");
        return;
    }
    desktop_handle_input(&desktop, {
        .pointer_x = app_button.x + 18,
        .pointer_y = app_button.y + 18,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.NORMAL || !desktop.windows[0].focused)
    {
        io::printn("FAIL: taskbar app button did not restore and focus the window");
        return;
    }

    desktop_handle_input(&desktop, { .start_pressed = true });
    if (!desktop.start_menu_open)
    {
        io::printn("FAIL: launcher input did not open the menu");
        return;
    }
    desktop_handle_input(&desktop, { .start_pressed = true });

    // Dragging a title bar moves the native window while the pointer is held.
    desktop_handle_input(&desktop, {
        .pointer_x = 100, .pointer_y = 70,
        .primary_pressed = true, .primary_down = true
    });
    desktop_handle_input(&desktop, {
        .pointer_x = 140, .pointer_y = 110,
        .primary_down = true
    });
    desktop_handle_input(&desktop, { .primary_released = true });
    if (desktop.windows[0].bounds.x != 112 || desktop.windows[0].bounds.y != 104)
    {
        io::printn("FAIL: title-bar dragging did not move the window");
        return;
    }

    // Bottom-right grip resizes the active window.
    desktop_handle_input(&desktop, {
        .pointer_x = 520, .pointer_y = 380,
        .primary_pressed = true, .primary_down = true
    });
    desktop_handle_input(&desktop, {
        .pointer_x = 560, .pointer_y = 410,
        .primary_down = true
    });
    desktop_handle_input(&desktop, { .primary_released = true });
    if (desktop.windows[0].bounds.width != 448 || desktop.windows[0].bounds.height != 306)
    {
        io::printn("FAIL: resize grip did not resize the window");
        return;
    }

    // Maximize toggles back to the original window bounds.
    desktop_handle_input(&desktop, {
        .pointer_x = desktop.windows[0].bounds.x + desktop.windows[0].bounds.width - 50,
        .pointer_y = desktop.windows[0].bounds.y + 16,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.MAXIMIZED)
    {
        io::printn("FAIL: maximize control did not maximize the window");
        return;
    }
    desktop_handle_input(&desktop, {
        .pointer_x = 590, .pointer_y = 16,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.NORMAL ||
        desktop.windows[0].bounds.width != 448)
    {
        io::printn("FAIL: maximize control did not restore the window");
        return;
    }

    // Minimize and close controls update the window lifecycle state.
    desktop_handle_input(&desktop, {
        .pointer_x = desktop.windows[0].bounds.x + desktop.windows[0].bounds.width - 84,
        .pointer_y = desktop.windows[0].bounds.y + 16,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.MINIMIZED)
    {
        io::printn("FAIL: minimize control did not minimize the window");
        return;
    }
    maximize_window(&desktop, 1);
    desktop_handle_input(&desktop, {
        .pointer_x = desktop.windows[0].bounds.x + desktop.windows[0].bounds.width - 18,
        .pointer_y = desktop.windows[0].bounds.y + 16,
        .primary_pressed = true
    });
    if (desktop.windows[0].mode != WindowMode.CLOSED)
    {
        io::printn("FAIL: close operation did not close the window");
        return;
    }

    // Malformed window counts must fail closed before array traversal.
    desktop.window_count = MAX_WINDOWS + 1;
    demo_pixels[0] = 0xFF010203;
    paint_desktop(&fb, &desktop);
    if (demo_pixels[0] != 0xFF010203)
    {
        io::printn("FAIL: invalid desktop state was rendered");
        return;
    }

    // Negative-origin rectangles are clipped without wrapping coordinates.
    demo_pixels[10 * 640 + 10] = 0xFF010203;
    paint_rect(&fb, {
        .x = -20,
        .y = -20,
        .width = 30,
        .height = 30
    }, 0xFFAABBCC);
    if (demo_pixels[0] != 0xFFAABBCC || demo_pixels[10 * 640 + 10] != 0xFF010203)
    {
        io::printn("FAIL: negative-origin rectangle clipping is incorrect");
        return;
    }

    // A large rectangle starting left of the screen may still intersect it.
    demo_pixels[20 * 640 + 100] = 0xFF010203;
    paint_rect(&fb, {
        .x = -600,
        .y = 20,
        .width = 700,
        .height = 10
    }, 0xFF123456);
    if (demo_pixels[20 * 640] != 0xFF123456 ||
        demo_pixels[20 * 640 + 100] != 0xFF010203)
    {
        io::printn("FAIL: partially visible oversized rectangle was clipped incorrectly");
        return;
    }

    io::printn("PASS: native Dock, launcher, window drag/resize/controls and renderer bounds checks");
}
