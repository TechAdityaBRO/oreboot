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
    return fb != null && fb.pixels != null && fb.width > 0 &&
        fb.height > 0 && fb.stride_pixels >= fb.width;
}

fn void paint_rect(Framebuffer* fb, Rect rect, uint color)
{
    if (!framebuffer_is_valid(fb)) return;

    int left = rect.x < 0 ? 0 : rect.x;
    int top = rect.y < 0 ? 0 : rect.y;
    int right = rect.x + rect.width;
    int bottom = rect.y + rect.height;
    if (right > fb.width) right = fb.width;
    if (bottom > fb.height) bottom = fb.height;
    if (right <= left || bottom <= top) return;

    for (int y = top; y < bottom; y++)
    {
        int row = y * fb.stride_pixels;
        for (int x = left; x < right; x++)
        {
            fb.pixels[row + x] = color;
        }
    }
}

fn void paint_desktop(Framebuffer* fb, DesktopState* desktop)
{
    if (!framebuffer_is_valid(fb) || desktop == null) return;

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

    // Taskbar is rendered by the native shell, not a browser document.
    paint_rect(fb, desktop.taskbar, COLOR_PANEL_EDGE);
    paint_rect(fb, {
        .x = desktop.taskbar.x,
        .y = desktop.taskbar.y + 1,
        .width = desktop.taskbar.width,
        .height = desktop.taskbar.height - 1
    }, COLOR_PANEL);
    paint_rect(fb, {
        .x = 18,
        .y = desktop.taskbar.y + 9,
        .width = 34,
        .height = 34
    }, COLOR_ACCENT);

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
    if (desktop == null) return;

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
