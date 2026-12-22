#ifndef OREBOOT_WINDOW_MANAGER_HPP
#define OREBOOT_WINDOW_MANAGER_HPP

#include <cstdint>
#include <optional>
#include <unordered_map>
#include "oreboot/ui_abi.h"

namespace oreboot::desktop {

struct Window {
    oreboot_window_id id;
    oreboot_rect bounds;
    oreboot_window_state state;
    bool focused;
};

class WindowManager {
public:
    bool create(oreboot_window_id id, oreboot_rect bounds);
    bool focus(oreboot_window_id id);
    bool minimize(oreboot_window_id id);
    bool close(oreboot_window_id id);
    std::optional<Window> get(oreboot_window_id id) const;
    std::optional<oreboot_window_id> focused_window() const;

private:
    std::unordered_map<oreboot_window_id, Window> windows_;
    std::optional<oreboot_window_id> focused_;
};

} // namespace oreboot::desktop

#endif
