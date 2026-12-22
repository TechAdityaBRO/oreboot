#include "oreboot_pglove_abi.h"

#include <assert.h>
#include <stddef.h>

int main(void) {
    _Static_assert(sizeof(oreboot_app_descriptor) == 88,
                   "PGlove descriptor size changed");
    _Static_assert(_Alignof(oreboot_app_descriptor) == 8,
                   "PGlove descriptor alignment changed");
    _Static_assert(offsetof(oreboot_app_descriptor, required_capabilities) == 8,
                   "PGlove capability field offset changed");
    _Static_assert(offsetof(oreboot_app_descriptor, name) == 24,
                   "PGlove name field offset changed");

    assert(OREBOOT_APP_ABI_MAJOR == 0u);
    assert(OREBOOT_APP_ABI_MINOR == 1u);
    assert(OREBOOT_CAP_WINDOW_CREATE == (UINT64_C(1) << 3));
    return 0;
}
