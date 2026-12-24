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
    return color_rgb(11, 18, 32);
}

fn Color panel_surface()
{
    return color_rgb(23, 34, 53);
}

fn Color panel_surface_hover()
{
    return color_rgb(34, 51, 76);
}

fn Color accent_blue()
{
    return color_rgb(91, 155, 255);
}

fn Color primary_text()
{
    return color_rgb(244, 247, 252);
}

fn Color secondary_text()
{
    return color_rgb(154, 174, 200);
}

fn Rect dock_rect(int screen_width, int screen_height)
{
    int dock_height = 64;
    return {
        .x = 0,
        .y = screen_height - dock_height,
        .width = screen_width,
        .height = dock_height
    };
}
