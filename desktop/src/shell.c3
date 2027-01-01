module oreboot::desktop;

const int MAX_WINDOWS = 8;

enum WindowMode
{
    NORMAL,
    MINIMIZED,
    MAXIMIZED,
    CLOSED
}

struct WindowState
{
    int id;
    Rect bounds;
    Rect restore_bounds;
    WindowMode mode;
    bool focused;
    char[48] title;
}

struct DesktopState
{
    int screen_width;
    int screen_height;
    bool start_menu_open;
    int focused_window_id;
    int window_count;
    WindowState[MAX_WINDOWS] windows;
    Rect dock;
    Rect start_menu;
    int drag_window_id;
    int drag_offset_x;
    int drag_offset_y;
    int resize_window_id;
}

fn bool desktop_state_is_valid(DesktopState* desktop)
{
    return desktop != null && desktop.screen_width > 0 &&
        desktop.screen_height > 0 && desktop.window_count >= 0 &&
        desktop.window_count <= MAX_WINDOWS;
}

fn void desktop_init(DesktopState* desktop, int screen_width, int screen_height)
{
    if (desktop == null || screen_width <= 0 || screen_height <= 0) return;
    desktop.screen_width = screen_width;
    desktop.screen_height = screen_height;
    desktop.start_menu_open = false;
    desktop.focused_window_id = -1;
    desktop.window_count = 0;
    desktop.drag_window_id = -1;
    desktop.resize_window_id = -1;
    desktop.drag_offset_x = 0;
    desktop.drag_offset_y = 0;
    desktop.dock = dock_rect(screen_width, screen_height);

    int menu_width = screen_width - 32;
    if (menu_width > 520) menu_width = 520;
    int menu_height = screen_height - desktop.dock.height - 32;
    if (menu_height > 420) menu_height = 420;
    if (menu_width < 220) menu_width = screen_width;
    if (menu_height < 120) menu_height = screen_height - desktop.dock.height;
    desktop.start_menu = {
        .x = (screen_width - menu_width) / 2,
        .y = screen_height - desktop.dock.height - menu_height - 12,
        .width = menu_width,
        .height = menu_height
    };
}


fn int taskbar_group_x(int screen_width)
{
    int x = (screen_width - 294) / 2;
    return x < 8 ? 8 : x;
}

fn Rect taskbar_start_button_rect(DesktopState* desktop)
{
    return { .x = taskbar_group_x(desktop.screen_width), .y = desktop.dock.y + 12, .width = 40, .height = 40 };
}

fn Rect taskbar_search_button_rect(DesktopState* desktop)
{
    return { .x = taskbar_group_x(desktop.screen_width) + 48, .y = desktop.dock.y + 13, .width = 44, .height = 38 };
}

fn Rect taskbar_app_button_rect(DesktopState* desktop, int slot)
{
    return { .x = taskbar_group_x(desktop.screen_width) + 102 + slot * 48, .y = desktop.dock.y + 13, .width = 38, .height = 38 };
}

fn bool desktop_rect_contains(Rect bounds, int x, int y)
{
    if (bounds.width <= 0 || bounds.height <= 0 || x < bounds.x || y < bounds.y) return false;
    long dx = (long)x - (long)bounds.x;
    long dy = (long)y - (long)bounds.y;
    return dx < (long)bounds.width && dy < (long)bounds.height;
}

fn void toggle_start_menu(DesktopState* desktop)
{
    if (!desktop_state_is_valid(desktop)) return;
    desktop.start_menu_open = !desktop.start_menu_open;
}

fn bool add_window(DesktopState* desktop, int id, Rect bounds)
{
    if (!desktop_state_is_valid(desktop) || desktop.window_count >= MAX_WINDOWS ||
        bounds.width < 220 || bounds.height < 140) return false;

    WindowState* window = &desktop.windows[desktop.window_count];
    window.id = id;
    window.bounds = bounds;
    window.restore_bounds = bounds;
    window.mode = WindowMode.NORMAL;
    window.focused = true;

    for (int i = 0; i < 48; i++)
    {
        window.title[i] = 0;
    }

    desktop.focused_window_id = id;
    desktop.window_count += 1;
    desktop.start_menu_open = false;
    return true;
}

fn void focus_window(DesktopState* desktop, int id)
{
    if (!desktop_state_is_valid(desktop)) return;
    desktop.focused_window_id = id;

    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        window.focused = window.id == id;
    }
}

fn void minimize_window(DesktopState* desktop, int id)
{
    if (!desktop_state_is_valid(desktop)) return;
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.id == id)
        {
            window.mode = WindowMode.MINIMIZED;
            window.focused = false;
        }
    }

    if (desktop.focused_window_id == id)
    {
        desktop.focused_window_id = -1;
    }
    if (desktop.drag_window_id == id) desktop.drag_window_id = -1;
    if (desktop.resize_window_id == id) desktop.resize_window_id = -1;
}

fn void maximize_window(DesktopState* desktop, int id)
{
    if (!desktop_state_is_valid(desktop)) return;
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.id == id)
        {
            if (window.mode == WindowMode.MAXIMIZED)
            {
                window.bounds = window.restore_bounds;
                window.mode = WindowMode.NORMAL;
            }
            else
            {
                window.restore_bounds = window.bounds;
                window.bounds = {
                    .x = 0,
                    .y = 0,
                    .width = desktop.screen_width,
                    .height = desktop.screen_height - desktop.dock.height
                };
                window.mode = WindowMode.MAXIMIZED;
            }
            focus_window(desktop, id);
        }
    }
}

fn void close_window(DesktopState* desktop, int id)
{
    if (!desktop_state_is_valid(desktop)) return;
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.id == id)
        {
            window.mode = WindowMode.CLOSED;
            window.focused = false;
        }
    }

    if (desktop.focused_window_id == id)
    {
        desktop.focused_window_id = -1;
    }
    if (desktop.drag_window_id == id) desktop.drag_window_id = -1;
    if (desktop.resize_window_id == id) desktop.resize_window_id = -1;
}
