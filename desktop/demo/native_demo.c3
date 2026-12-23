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
    if (demo_pixels[0] != 0xFF121826)
    {
        io::printn("FAIL: framebuffer background was not painted");
        return;
    }
    if (demo_pixels[416 * 640] != 0xFF35435A)
    {
        io::printn("FAIL: full-width Dock edge was not painted");
        return;
    }

    desktop_handle_input(&desktop, { .start_pressed = true });
    if (!desktop.start_menu_open)
    {
        io::printn("FAIL: launcher input did not open the menu");
        return;
    }

    paint_desktop(&fb, &desktop);
    io::printn("PASS: C3 shell, full-width Dock, framebuffer and launcher input");
}
