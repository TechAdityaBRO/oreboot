#ifndef OREBOOT_KERNEL_H
#define OREBOOT_KERNEL_H

#include <stdint.h>

#define OREBOOT_KERNEL_ABI_VERSION 1u

typedef struct {
    uint64_t base;
    uint64_t length;
} oreboot_memory_region;

uint32_t oreboot_kernel_abi_version(void);
int oreboot_memory_region_is_valid(const oreboot_memory_region *region);

#endif
