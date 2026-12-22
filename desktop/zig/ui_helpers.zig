//! Small Zig desktop-side utility prototype.
pub const Rect = extern struct {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
};

pub fn isUsable(rect: Rect) bool {
    return rect.width > 0 and rect.height > 0;
}

test "rejects zero-sized rectangles" {
    const std = @import("std");
    try std.testing.expect(!isUsable(.{ .x = 0, .y = 0, .width = 0, .height = 10 }));
    try std.testing.expect(isUsable(.{ .x = 0, .y = 0, .width = 800, .height = 600 }));
}
