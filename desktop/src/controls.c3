module oreboot::desktop;

// Small, allocation-free controls for the native Oreboot UI toolkit.
// Input is normalized by the caller; this module never reads hardware.

struct UiButton
{
    Rect bounds;
    bool hovered;
    bool pressed;
    bool focused;
    bool disabled;
}

const uint UI_BUTTON_IDLE = 0xFF22334C;
const uint UI_BUTTON_HOVER = 0xFF2D4667;
const uint UI_BUTTON_PRESSED = 0xFF19304F;
const uint UI_BUTTON_DISABLED = 0xFF202A39;
const uint UI_BUTTON_BORDER = 0xFF52749D;
const uint UI_BUTTON_FOCUS = 0xFF8AB8FF;
const uint UI_CARD_SURFACE = 0xFF172235;
const uint UI_CARD_BORDER = 0xFF30415B;
const uint UI_SEPARATOR = 0xFF30415B;

fn bool ui_rect_contains(Rect bounds, int x, int y)
{
    if (bounds.width <= 0 || bounds.height <= 0) return false;
    if (x < bounds.x || y < bounds.y) return false;
    // Widen before subtraction so extreme signed coordinates cannot overflow.
    long dx = (long)x - (long)bounds.x;
    long dy = (long)y - (long)bounds.y;
    return dx < (long)bounds.width && dy < (long)bounds.height;
}

fn void ui_button_init(UiButton* button, Rect bounds)
{
    if (button == null) return;
    button.bounds = bounds;
    button.hovered = false;
    button.pressed = false;
    button.focused = false;
    button.disabled = false;
}

// Returns true only for a press begun and released inside the enabled button.
fn bool ui_button_update(
    UiButton* button,
    int pointer_x,
    int pointer_y,
    bool primary_pressed,
    bool primary_released,
    bool primary_down
)
{
    if (button == null) return false;

    bool inside = ui_rect_contains(button.bounds, pointer_x, pointer_y);
    button.hovered = inside && !button.disabled;

    if (button.disabled)
    {
        button.pressed = false;
        return false;
    }

    if (primary_pressed && inside)
    {
        button.pressed = true;
    }

    bool activated = primary_released && button.pressed && inside;
    if (primary_released || !primary_down)
    {
        button.pressed = false;
    }
    return activated;
}

fn void ui_button_paint(Framebuffer* fb, UiButton* button)
{
    if (fb == null || button == null) return;

    uint fill = UI_BUTTON_IDLE;
    if (button.disabled)
    {
        fill = UI_BUTTON_DISABLED;
    }
    else if (button.pressed)
    {
        fill = UI_BUTTON_PRESSED;
    }
    else if (button.hovered)
    {
        fill = UI_BUTTON_HOVER;
    }

    paint_rect(fb, button.bounds, button.focused ? UI_BUTTON_FOCUS : UI_BUTTON_BORDER);
    if (button.bounds.width <= 2 || button.bounds.height <= 2 ||
        button.bounds.x >= fb.width || button.bounds.y >= fb.height ||
        button.bounds.x == 2147483647 || button.bounds.y == 2147483647) return;
    Rect inner = {
        .x = button.bounds.x + 1,
        .y = button.bounds.y + 1,
        .width = button.bounds.width - 2,
        .height = button.bounds.height - 2
    };
    paint_rect(fb, inner, fill);
}

fn void ui_card_paint(Framebuffer* fb, Rect bounds)
{
    if (fb == null) return;
    paint_rect(fb, bounds, UI_CARD_BORDER);
    if (bounds.width <= 2 || bounds.height <= 2 ||
        bounds.x >= fb.width || bounds.y >= fb.height ||
        bounds.x == 2147483647 || bounds.y == 2147483647) return;
    paint_rect(fb, {
        .x = bounds.x + 1,
        .y = bounds.y + 1,
        .width = bounds.width - 2,
        .height = bounds.height - 2
    }, UI_CARD_SURFACE);
}

fn void ui_separator_paint(Framebuffer* fb, int x, int y, int width)
{
    if (fb == null || width <= 0) return;
    paint_rect(fb, { .x = x, .y = y, .width = width, .height = 1 }, UI_SEPARATOR);
}
