#ifndef OREBOOT_UI_ABI_H
#define OREBOOT_UI_ABI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef uint32_t oreboot_window_id;

typedef struct oreboot_rect {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
} oreboot_rect;

typedef enum oreboot_window_state {
    OREBOOT_WINDOW_NORMAL = 0,
    OREBOOT_WINDOW_MINIMIZED = 1,
    OREBOOT_WINDOW_MAXIMIZED = 2,
    OREBOOT_WINDOW_CLOSED = 3
} oreboot_window_state;

/* Stable, C-compatible starter contract shared by desktop language modules. */
int oreboot_rect_is_valid(const oreboot_rect *rect);
uint32_t oreboot_ui_abi_version(void);

#ifdef __cplusplus
}
#endif

#endif
