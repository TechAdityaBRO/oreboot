//! Freestanding-friendly kernel utility prototype.
pub const abi_version: u32 = 1;

pub const MemoryRegion = extern struct {
    base: u64,
    length: u64,
};

pub fn isValid(region: MemoryRegion) bool {
    return region.length != 0 and region.base <= (std.math.maxInt(u64) - region.length);
}

const std = @import("std");

test "memory region validation rejects empty and overflowing ranges" {
    try std.testing.expect(!isValid(.{ .base = 0, .length = 0 }));
    try std.testing.expect(isValid(.{ .base = 0x1000, .length = 0x1000 }));
    try std.testing.expect(!isValid(.{ .base = std.math.maxInt(u64), .length = 2 }));
}
