module oreboot::desktop;

// Oreboot's first desktop palette: deep slate surfaces with a bright blue accent.
// These are original project theme values, not Windows system assets.
struct Color
{
    char red;
    char green;
    char blue;
    char alpha;
}

struct Rect
{
    int x;
    int y;
    int width;
    int height;
}

fn Color color_rgb(char red, char green, char blue)
{
    return { .red = red, .green = green, .blue = blue, .alpha = 255 };
}

fn Color desktop_background()
{
    return color_rgb(18, 24, 38);
}

fn Color panel_surface()
{
    return color_rgb(28, 36, 54);
}

fn Color panel_surface_hover()
{
    return color_rgb(42, 55, 78);
}

fn Color accent_blue()
{
    return color_rgb(45, 125, 245);
}

fn Color primary_text()
{
    return color_rgb(242, 246, 252);
}

fn Color secondary_text()
{
    return color_rgb(166, 180, 201);
}

fn Rect taskbar_rect(int screen_width, int screen_height)
{
    int taskbar_height = 52;
    return {
        .x = 0,
        .y = screen_height - taskbar_height,
        .width = screen_width,
        .height = taskbar_height
    };
}
