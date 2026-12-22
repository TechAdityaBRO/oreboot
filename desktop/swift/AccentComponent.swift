// A tiny Swift UI component prototype using only the C-compatible value boundary.
// This does not use SwiftUI and is not yet linked into a bootable Oreboot desktop.

public struct OrebootAccent {
    public let red: UInt8
    public let green: UInt8
    public let blue: UInt8

    public init(red: UInt8, green: UInt8, blue: UInt8) {
        self.red = red
        self.green = green
        self.blue = blue
    }
}

@_cdecl("oreboot_swift_accent_component_version")
public func orebootSwiftAccentComponentVersion() -> UInt32 {
    return 1
}

@_cdecl("oreboot_swift_accent_component_color")
public func orebootSwiftAccentComponentColor(
    _ channel: UInt32
) -> UInt32 {
    switch channel {
    case 0: return 45   // red
    case 1: return 125  // green
    case 2: return 245  // blue
    default: return 0
    }
}
