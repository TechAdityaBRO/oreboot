module oreboot::desktop;

// Native software renderer for the Oreboot desktop.
// The kernel/display driver supplies a mapped 32-bit framebuffer. This module
// owns no hardware and never allocates memory; callers provide the buffer.
const uint COLOR_BACKGROUND = 0xFF121826;
const uint COLOR_PANEL      = 0xFF1C2436;
const uint COLOR_PANEL_EDGE = 0xFF35435A;
const uint COLOR_WINDOW     = 0xFF202B40;
const uint COLOR_TITLEBAR   = 0xFF293750;
const uint COLOR_ACCENT     = 0xFF2D7DF5;
const uint COLOR_TEXT       = 0xFFF2F6FC;
const uint COLOR_MUTED      = 0xFFA6B4C9;

struct Framebuffer
{
    uint* pixels;
    int width;
    int height;
    int stride_pixels;
}

struct NativeDesktopInput
{
    int pointer_x;
    int pointer_y;
    bool primary_pressed;
    bool primary_released;
    bool start_pressed;
}

fn bool framebuffer_is_valid(Framebuffer* fb)
{
    if (fb == null || fb.pixels == null || fb.width <= 0 ||
        fb.height <= 0 || fb.stride_pixels < fb.width) return false;

    // Keep row-offset arithmetic in signed 32-bit range before indexing.
    // The caller must still provide stride_pixels * height writable pixels.
    return fb.height <= 2147483647 / fb.stride_pixels;
}

fn void paint_rect(Framebuffer* fb, Rect rect, uint color)
{
    if (!framebuffer_is_valid(fb) || rect.width <= 0 || rect.height <= 0) return;

    // Clip using subtraction rather than x + width, which could overflow.
    // INT_MIN cannot intersect the screen because width/height are signed int.
    if (rect.x >= fb.width || rect.y >= fb.height ||
        rect.x == (-2147483647 - 1) || rect.y == (-2147483647 - 1)) return;

    int left = 0;
    int top = 0;
    int draw_width = rect.width;
    int draw_height = rect.height;
    if (rect.x < 0)
    {
        int clipped = -rect.x;
        if (draw_width <= clipped) return;
        draw_width -= clipped;
    }
    else
    {
        left = rect.x;
    }
    if (rect.y < 0)
    {
        int clipped = -rect.y;
        if (draw_height <= clipped) return;
        draw_height -= clipped;
    }
    else
    {
        top = rect.y;
    }
    if (draw_width > fb.width - left) draw_width = fb.width - left;
    if (draw_height > fb.height - top) draw_height = fb.height - top;
    if (draw_width <= 0 || draw_height <= 0) return;

    int right = left + draw_width;
    int bottom = top + draw_height;
    for (int y = top; y < bottom; y++)
    {
        int row = y * fb.stride_pixels;
        for (int x = left; x < right; x++)
        {
            fb.pixels[row + x] = color;
        }
    }
}

fn void paint_dock(Framebuffer* fb, DesktopState* desktop)
{
    Rect dock = desktop.dock;
    paint_rect(fb, dock, COLOR_PANEL_EDGE);
    paint_rect(fb, {
        .x = dock.x,
        .y = dock.y + 1,
        .width = dock.width,
        .height = dock.height - 1
    }, COLOR_PANEL);

    // Launcher remains at the left edge; application icons are centered.
    paint_rect(fb, {
        .x = 18,
        .y = dock.y + 13,
        .width = 38,
        .height = 38
    }, COLOR_ACCENT);
    paint_rect(fb, {
        .x = 28,
        .y = dock.y + 23,
        .width = 18,
        .height = 18
    }, COLOR_TEXT);

    int icon_size = 38;
    int icon_gap = 12;
    int icon_count = 4;
    int group_width = icon_count * icon_size + (icon_count - 1) * icon_gap;
    int icon_x = (fb.width - group_width) / 2;
    int icon_y = dock.y + 13;

    for (int i = 0; i < icon_count; i++)
    {
        int x = icon_x + i * (icon_size + icon_gap);
        uint icon_color = COLOR_WINDOW;
        if (i == 0) icon_color = 0xFF2C496D;
        if (i == 1) icon_color = 0xFF355B50;
        if (i == 2) icon_color = 0xFF59446E;
        if (i == 3) icon_color = 0xFF65523A;

        paint_rect(fb, {
            .x = x,
            .y = icon_y,
            .width = icon_size,
            .height = icon_size
        }, icon_color);
        paint_rect(fb, {
            .x = x + 9,
            .y = icon_y + 9,
            .width = 20,
            .height = 20
        }, COLOR_TEXT);

        // Small activity marker under each app icon.
        paint_rect(fb, {
            .x = x + 16,
            .y = dock.y + 55,
            .width = 6,
            .height = 3
        }, i < desktop.window_count ? COLOR_ACCENT : COLOR_MUTED);
    }

    // Minimal system-tray indicators at the right edge.
    paint_rect(fb, {
        .x = fb.width - 112,
        .y = dock.y + 25,
        .width = 16,
        .height = 12
    }, COLOR_MUTED);
    paint_rect(fb, {
        .x = fb.width - 84,
        .y = dock.y + 22,
        .width = 18,
        .height = 15
    }, COLOR_MUTED);
    paint_rect(fb, {
        .x = fb.width - 52,
        .y = dock.y + 24,
        .width = 30,
        .height = 13
    }, COLOR_ACCENT);
}

fn void paint_desktop(Framebuffer* fb, DesktopState* desktop)
{
    if (!framebuffer_is_valid(fb) || !desktop_state_is_valid(desktop)) return;

    paint_rect(fb, { .x = 0, .y = 0, .width = fb.width, .height = fb.height }, COLOR_BACKGROUND);

    // Draw native application windows from back to front in scene order.
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.mode == WindowMode.CLOSED || window.mode == WindowMode.MINIMIZED) continue;

        Rect bounds = window.bounds;
        paint_rect(fb, bounds, COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = bounds.x + 1,
            .y = bounds.y + 1,
            .width = bounds.width - 2,
            .height = bounds.height - 2
        }, COLOR_WINDOW);
        paint_rect(fb, {
            .x = bounds.x + 1,
            .y = bounds.y + 1,
            .width = bounds.width - 2,
            .height = 34
        }, window.focused ? COLOR_TITLEBAR : COLOR_PANEL);
        if (window.focused)
        {
            paint_rect(fb, {
                .x = bounds.x + 1,
                .y = bounds.y + 1,
                .width = 3,
                .height = bounds.height - 2
            }, COLOR_ACCENT);
        }
    }

    paint_dock(fb, desktop);

    if (desktop.start_menu_open)
    {
        paint_rect(fb, desktop.start_menu, COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = desktop.start_menu.x + 1,
            .y = desktop.start_menu.y + 1,
            .width = desktop.start_menu.width - 2,
            .height = desktop.start_menu.height - 2
        }, COLOR_PANEL);
        paint_rect(fb, {
            .x = desktop.start_menu.x + 18,
            .y = desktop.start_menu.y + 18,
            .width = desktop.start_menu.width - 36,
            .height = 38
        }, COLOR_WINDOW);
    }
}

// This is an input adapter for normalized events. A kernel input service must
// supply events; this function does not read PS/2, USB, or device registers.
fn void desktop_handle_input(DesktopState* desktop, NativeDesktopInput input)
{
    if (!desktop_state_is_valid(desktop)) return;

    if (input.start_pressed)
    {
        toggle_start_menu(desktop);
    }

    if (!input.primary_pressed || desktop.start_menu_open) return;

    // Focus the topmost visible window under the pointer.
    for (int i = desktop.window_count - 1; i >= 0; i--)
    {
        WindowState* window = &desktop.windows[i];
        if (window.mode == WindowMode.CLOSED || window.mode == WindowMode.MINIMIZED) continue;

        Rect r = window.bounds;
        if (input.pointer_x >= r.x && input.pointer_x < r.x + r.width &&
            input.pointer_y >= r.y && input.pointer_y < r.y + r.height)
        {
            focus_window(desktop, window.id);
            return;
        }
    }

    desktop.focused_window_id = -1;
    for (int i = 0; i < desktop.window_count; i++)
    {
        desktop.windows[i].focused = false;
    }
}
