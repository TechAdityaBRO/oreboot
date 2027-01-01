#include "window_manager.hpp"

#include <cassert>
#include <cstdio>

int main() {
    using namespace oreboot::desktop;

    WindowManager manager;
    const oreboot_rect bounds{32, 48, 640, 400};

    assert(oreboot_ui_abi_version() == 1);
    assert(manager.create(1, bounds));
    assert(manager.focused_window().has_value());
    assert(*manager.focused_window() == 1);

    assert(manager.create(2, oreboot_rect{80, 90, 320, 240}));
    assert(*manager.focused_window() == 2);
    assert(manager.minimize(2));
    assert(!manager.focus(2));
    assert(manager.focus(1));

    const auto first = manager.get(1);
    assert(first.has_value());
    assert(first->state == OREBOOT_WINDOW_NORMAL);
    assert(first->focused);

    assert(manager.close(1));
    assert(!manager.focus(1));

    std::puts("PASS: C++ window manager and C UI ABI");
    return 0;
}
