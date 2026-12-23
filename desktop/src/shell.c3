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
    desktop.dock = dock_rect(screen_width, screen_height);

    desktop.start_menu = {
        .x = (screen_width - 520) / 2,
        .y = screen_height - desktop.dock.height - 420,
        .width = 520,
        .height = 420
    };
}

fn void toggle_start_menu(DesktopState* desktop)
{
    if (!desktop_state_is_valid(desktop)) return;
    desktop.start_menu_open = !desktop.start_menu_open;
}

fn bool add_window(DesktopState* desktop, int id, Rect bounds)
{
    if (!desktop_state_is_valid(desktop) || desktop.window_count >= MAX_WINDOWS) return false;

    WindowState* window = &desktop.windows[desktop.window_count];
    window.id = id;
    window.bounds = bounds;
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
}

fn void maximize_window(DesktopState* desktop, int id)
{
    if (!desktop_state_is_valid(desktop)) return;
    for (int i = 0; i < desktop.window_count; i++)
    {
        WindowState* window = &desktop.windows[i];
        if (window.id == id)
        {
            window.mode = WindowMode.MAXIMIZED;
            window.bounds = {
                .x = 0,
                .y = 0,
                .width = desktop.screen_width,
                .height = desktop.screen_height - desktop.dock.height
            };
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
}
