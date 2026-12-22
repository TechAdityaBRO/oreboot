#include "oreboot/ui_abi.h"

int oreboot_rect_is_valid(const oreboot_rect *rect) {
    if (rect == 0) {
        return 0;
    }

    return rect->width > 0 && rect->height > 0;
}

uint32_t oreboot_ui_abi_version(void) {
    return 1;
}
