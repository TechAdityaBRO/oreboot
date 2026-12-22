#include "oreboot_kernel.h"

uint32_t oreboot_kernel_abi_version(void) {
    return OREBOOT_KERNEL_ABI_VERSION;
}

int oreboot_memory_region_is_valid(const oreboot_memory_region *region) {
    if (region == 0 || region->length == 0) {
        return 0;
    }
    return region->base <= UINT64_MAX - region->length;
}
