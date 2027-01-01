module oreboot::desktop;
import std::io;

uint[160 * 100] ui_pixels;

fn void main()
{
    Framebuffer fb = {
        .pixels = &ui_pixels[0],
        .width = 160,
        .height = 100,
        .stride_pixels = 160
    };

    UiButton button;
    ui_button_init(&button, { .x = 10, .y = 10, .width = 60, .height = 24 });

    // Pointer enter and press show the hover/pressed states.
    ui_button_update(&button, 20, 20, false, false, false);
    if (!button.hovered)
    {
        io::printn("FAIL: button did not enter hover state");
        return;
    }
    ui_button_update(&button, 20, 20, true, false, true);
    if (!button.pressed)
    {
        io::printn("FAIL: button did not enter pressed state");
        return;
    }

    // Releasing outside must not activate the control.
    bool activated = ui_button_update(&button, 100, 80, false, true, false);
    if (activated || button.pressed)
    {
        io::printn("FAIL: release outside activated or stuck the button");
        return;
    }

    // A complete click inside activates exactly on release.
    ui_button_update(&button, 20, 20, true, false, true);
    activated = ui_button_update(&button, 20, 20, false, true, false);
    if (!activated)
    {
        io::printn("FAIL: valid button click did not activate");
        return;
    }

    // Disabled controls cannot activate and do not report hover.
    button.disabled = true;
    ui_button_update(&button, 20, 20, true, false, true);
    activated = ui_button_update(&button, 20, 20, false, true, false);
    if (activated || button.hovered || button.pressed)
    {
        io::printn("FAIL: disabled button accepted input");
        return;
    }

    // Paint primitives use the existing clipped framebuffer renderer.
    button.disabled = false;
    button.focused = true;
    ui_button_paint(&fb, &button);
    ui_card_paint(&fb, { .x = 80, .y = 10, .width = 60, .height = 40 });
    ui_separator_paint(&fb, 10, 60, 80);

    if (ui_pixels[10 * 160 + 10] != UI_BUTTON_FOCUS ||
        ui_pixels[11 * 160 + 11] != UI_BUTTON_IDLE ||
        ui_pixels[10 * 160 + 80] != UI_CARD_BORDER ||
        ui_pixels[11 * 160 + 81] != UI_CARD_SURFACE ||
        ui_pixels[60 * 160 + 10] != UI_SEPARATOR)
    {
        io::printn("FAIL: button, card or separator paint output is incorrect");
        return;
    }

    io::printn("PASS: native button states, click capture, disabled input and card/separator rendering");
}
