#ifndef OREBOOT_PGLOVE_ABI_H
#define OREBOOT_PGLOVE_ABI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define OREBOOT_APP_ABI_MAJOR 0u
#define OREBOOT_APP_ABI_MINOR 1u
#define OREBOOT_APP_NAME_CAPACITY 64u

#define OREBOOT_CAP_FILE_READ       (UINT64_C(1) << 0)
#define OREBOOT_CAP_FILE_WRITE      (UINT64_C(1) << 1)
#define OREBOOT_CAP_NETWORK_CLIENT  (UINT64_C(1) << 2)
#define OREBOOT_CAP_WINDOW_CREATE   (UINT64_C(1) << 3)
#define OREBOOT_CAP_INPUT_EVENTS    (UINT64_C(1) << 4)
#define OREBOOT_CAP_CLIPBOARD_READ  (UINT64_C(1) << 5)
#define OREBOOT_CAP_CLIPBOARD_WRITE (UINT64_C(1) << 6)
#define OREBOOT_CAP_AUDIO_OUTPUT    (UINT64_C(1) << 7)

/*
 * Metadata only. The OS must independently enforce granted capabilities.
 * name is a NUL-terminated UTF-8 identifier.
 */
typedef struct oreboot_app_descriptor {
    uint32_t struct_size;
    uint16_t abi_major;
    uint16_t abi_minor;
    uint64_t required_capabilities;
    uint64_t optional_capabilities;
    uint8_t name[OREBOOT_APP_NAME_CAPACITY];
} oreboot_app_descriptor;

#ifdef __cplusplus
}
#endif

#endif /* OREBOOT_PGLOVE_ABI_H */
