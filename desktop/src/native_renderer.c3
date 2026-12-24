module oreboot::desktop;

// Native software renderer for the Oreboot desktop.
// The kernel/display driver supplies a mapped 32-bit framebuffer. This module
// owns no hardware and never allocates memory; callers provide the buffer.
const uint COLOR_BACKGROUND = 0xFF0B1220;
const uint COLOR_PANEL      = 0xFF172235;
const uint COLOR_PANEL_EDGE = 0xFF30415B;
const uint COLOR_WINDOW     = 0xFF111C2D;
const uint COLOR_TITLEBAR   = 0xFF1C2B42;
const uint COLOR_ACCENT     = 0xFF5B9BFF;
const uint COLOR_TEXT       = 0xFFF4F7FC;
const uint COLOR_MUTED      = 0xFF9AAEC8;
const uint COLOR_CLOSE      = 0xFFE76D78;
const uint COLOR_WARNING    = 0xFFE9B65F;
const uint COLOR_SUCCESS    = 0xFF61C69A;
const uint COLOR_CARD       = 0xFF22334C;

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
    bool primary_down;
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

    // Draw native windows with layered surfaces, title controls and resize affordance.
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.mode == WindowMode.CLOSED || window.mode == WindowMode.MINIMIZED) continue;

        Rect bounds = window.bounds;
        if (bounds.width < 160 || bounds.height < 100) continue;
        paint_rect(fb, {
            .x = bounds.x + 5, .y = bounds.y + 7,
            .width = bounds.width, .height = bounds.height
        }, 0x99040A13);
        paint_rect(fb, bounds, window.focused ? COLOR_ACCENT : COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = bounds.x + 1, .y = bounds.y + 1,
            .width = bounds.width - 2, .height = bounds.height - 2
        }, COLOR_WINDOW);
        paint_rect(fb, {
            .x = bounds.x + 1, .y = bounds.y + 1,
            .width = bounds.width - 2, .height = 36
        }, window.focused ? COLOR_TITLEBAR : COLOR_PANEL);
        paint_rect(fb, {
            .x = bounds.x + 1, .y = bounds.y + 36,
            .width = bounds.width - 2, .height = 1
        }, COLOR_PANEL_EDGE);

        // Familiar native window controls: minimize, maximize/restore, close.
        int controls_x = bounds.x + bounds.width - 96;
        int controls_y = bounds.y + 12;
        paint_rect(fb, { .x = controls_x, .y = controls_y + 8, .width = 12, .height = 2 }, COLOR_MUTED);
        paint_rect(fb, { .x = controls_x + 30, .y = controls_y, .width = 12, .height = 10 }, COLOR_SUCCESS);
        paint_rect(fb, { .x = controls_x + 32, .y = controls_y + 2, .width = 8, .height = 6 }, COLOR_TITLEBAR);
        paint_rect(fb, { .x = controls_x + 60, .y = controls_y, .width = 12, .height = 12 }, COLOR_CLOSE);
        paint_rect(fb, { .x = controls_x + 63, .y = controls_y + 3, .width = 6, .height = 6 }, COLOR_TEXT);

        // Content hierarchy: navigation rail, page heading and lightweight cards.
        paint_rect(fb, {
            .x = bounds.x + 12, .y = bounds.y + 50,
            .width = 54, .height = bounds.height - 64
        }, COLOR_PANEL);
        paint_rect(fb, {
            .x = bounds.x + 82, .y = bounds.y + 54,
            .width = bounds.width - 106, .height = 8
        }, COLOR_MUTED);
        paint_rect(fb, {
            .x = bounds.x + 82, .y = bounds.y + 72,
            .width = (bounds.width - 124) / 2, .height = 66
        }, COLOR_CARD);
        paint_rect(fb, {
            .x = bounds.x + 94, .y = bounds.y + 86,
            .width = (bounds.width - 148) / 4, .height = 5
        }, COLOR_ACCENT);
        paint_rect(fb, {
            .x = bounds.x + 82 + (bounds.width - 124) / 2 + 12,
            .y = bounds.y + 72,
            .width = (bounds.width - 124) / 2, .height = 66
        }, COLOR_CARD);
        paint_rect(fb, {
            .x = bounds.x + 82, .y = bounds.y + 150,
            .width = bounds.width - 106, .height = 5
        }, COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = bounds.x + 82, .y = bounds.y + 166,
            .width = bounds.width - 136, .height = 5
        }, COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = bounds.x + 82, .y = bounds.y + 182,
            .width = bounds.width - 166, .height = 5
        }, COLOR_PANEL_EDGE);

        // Bottom-right grip communicates that the window can be resized.
        paint_rect(fb, {
            .x = bounds.x + bounds.width - 14,
            .y = bounds.y + bounds.height - 5,
            .width = 8, .height = 1
        }, COLOR_MUTED);
        paint_rect(fb, {
            .x = bounds.x + bounds.width - 9,
            .y = bounds.y + bounds.height - 10,
            .width = 1, .height = 6
        }, COLOR_MUTED);
    }
    paint_dock(fb, desktop);

    if (desktop.start_menu_open)
    {
        Rect menu = desktop.start_menu;
        paint_rect(fb, {
            .x = menu.x + 5, .y = menu.y + 7,
            .width = menu.width, .height = menu.height
        }, 0x99040A13);
        paint_rect(fb, menu, COLOR_PANEL_EDGE);
        paint_rect(fb, {
            .x = menu.x + 1, .y = menu.y + 1,
            .width = menu.width - 2, .height = menu.height - 2
        }, COLOR_PANEL);
        paint_rect(fb, {
            .x = menu.x + 18, .y = menu.y + 18,
            .width = menu.width - 36, .height = 38
        }, COLOR_WINDOW);
        paint_rect(fb, {
            .x = menu.x + 32, .y = menu.y + 34,
            .width = menu.width - 64, .height = 5
        }, COLOR_MUTED);

        int tile_width = (menu.width - 60) / 2;
        if (tile_width > 210) tile_width = 210;
        int tile_y = menu.y + 76;
        for (int tile = 0; tile < 4; tile++)
        {
            int column = tile % 2;
            int row = tile / 2;
            int tile_x = menu.x + 20 + column * (tile_width + 12);
            int y = tile_y + row * 78;
            paint_rect(fb, {
                .x = tile_x, .y = y,
                .width = tile_width, .height = 64
            }, COLOR_CARD);
            paint_rect(fb, {
                .x = tile_x + 14, .y = y + 14,
                .width = 28, .height = 28
            }, tile == 0 ? COLOR_ACCENT : (tile == 1 ? COLOR_SUCCESS : COLOR_MUTED));
            paint_rect(fb, {
                .x = tile_x + 54, .y = y + 20,
                .width = tile_width - 70, .height = 5
            }, COLOR_TEXT);
            paint_rect(fb, {
                .x = tile_x + 54, .y = y + 34,
                .width = (tile_width - 86) / 2, .height = 4
            }, COLOR_MUTED);
        }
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

    if (input.primary_released)
    {
        desktop.drag_window_id = -1;
        desktop.resize_window_id = -1;
    }

    // Continue pointer operations while the primary button is held.
    if (input.primary_down && desktop.drag_window_id >= 0)
    {
        for (int i = 0; i < desktop.window_count; i++)
        {
            WindowState* window = &desktop.windows[i];
            if (window.id != desktop.drag_window_id || window.mode == WindowMode.MAXIMIZED) continue;
            int x = input.pointer_x - desktop.drag_offset_x;
            int y = input.pointer_y - desktop.drag_offset_y;
            if (x < 80 - window.bounds.width) x = 80 - window.bounds.width;
            if (x > desktop.screen_width - 80) x = desktop.screen_width - 80;
            if (y < 0) y = 0;
            if (y > desktop.dock.y - 36) y = desktop.dock.y - 36;
            window.bounds.x = x;
            window.bounds.y = y;
            break;
        }
    }
    if (input.primary_down && desktop.resize_window_id >= 0)
    {
        for (int i = 0; i < desktop.window_count; i++)
        {
            WindowState* window = &desktop.windows[i];
            if (window.id != desktop.resize_window_id || window.mode == WindowMode.MAXIMIZED) continue;
            int width = input.pointer_x - window.bounds.x;
            int height = input.pointer_y - window.bounds.y;
            if (width < 220) width = 220;
            if (height < 140) height = 140;
            int max_width = desktop.screen_width - window.bounds.x;
            int max_height = desktop.dock.y - window.bounds.y;
            if (max_width >= 220 && width > max_width) width = max_width;
            if (max_height >= 140 && height > max_height) height = max_height;
            window.bounds.width = width;
            window.bounds.height = height;
            break;
        }
    }

    if (!input.primary_pressed) return;

    // Launcher button on the left side of the Dock.
    if (input.pointer_y >= desktop.dock.y &&
        input.pointer_x >= 0 && input.pointer_x < 72)
    {
        toggle_start_menu(desktop);
        return;
    }

    if (desktop.start_menu_open)
    {
        Rect menu = desktop.start_menu;
        if (input.pointer_x < menu.x || input.pointer_x >= menu.x + menu.width ||
            input.pointer_y < menu.y || input.pointer_y >= menu.y + menu.height)
        {
            desktop.start_menu_open = false;
        }
        return;
    }

    // Focus and operate the topmost visible window under the pointer.
    for (int i = desktop.window_count - 1; i >= 0; i--)
    {
        WindowState* window = &desktop.windows[i];
        if (window.mode == WindowMode.CLOSED || window.mode == WindowMode.MINIMIZED) continue;

        Rect r = window.bounds;
        if (input.pointer_x < r.x || input.pointer_x >= r.x + r.width ||
            input.pointer_y < r.y || input.pointer_y >= r.y + r.height) continue;

        focus_window(desktop, window.id);
        int local_x = input.pointer_x - r.x;
        int local_y = input.pointer_y - r.y;

        if (local_y < 36)
        {
            if (local_x >= r.width - 36)
            {
                close_window(desktop, window.id);
            }
            else if (local_x >= r.width - 68)
            {
                maximize_window(desktop, window.id);
            }
            else if (local_x >= r.width - 100)
            {
                minimize_window(desktop, window.id);
            }
            else
            {
                desktop.drag_window_id = window.id;
                desktop.resize_window_id = -1;
                desktop.drag_offset_x = local_x;
                desktop.drag_offset_y = local_y;
            }
        }
        else if (local_x >= r.width - 18 && local_y >= r.height - 18 &&
                 window.mode != WindowMode.MAXIMIZED)
        {
            desktop.resize_window_id = window.id;
            desktop.drag_window_id = -1;
        }
        return;
    }

    desktop.focused_window_id = -1;
    for (int i = 0; i < desktop.window_count; i++)
    {
        desktop.windows[i].focused = false;
    }
}
