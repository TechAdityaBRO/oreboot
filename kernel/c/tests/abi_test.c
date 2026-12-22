#include "oreboot_kernel.h"

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    const oreboot_memory_region valid = { .base = 0x1000, .length = 0x1000 };
    const oreboot_memory_region empty = { .base = 0x1000, .length = 0 };
    const oreboot_memory_region overflow = { .base = UINT64_MAX - 3, .length = 8 };

    assert(oreboot_kernel_abi_version() == OREBOOT_KERNEL_ABI_VERSION);
    assert(oreboot_memory_region_is_valid(&valid) == 1);
    assert(oreboot_memory_region_is_valid(&empty) == 0);
    assert(oreboot_memory_region_is_valid(&overflow) == 0);
    assert(oreboot_memory_region_is_valid(NULL) == 0);

    puts("Oreboot kernel C ABI tests passed.");
    return 0;
}
