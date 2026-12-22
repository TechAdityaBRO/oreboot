#include "window_manager.hpp"

namespace oreboot::desktop {

bool WindowManager::create(oreboot_window_id id, oreboot_rect bounds) {
    if (id == 0 || !oreboot_rect_is_valid(&bounds) || windows_.contains(id)) {
        return false;
    }

    windows_.emplace(id, Window{id, bounds, OREBOOT_WINDOW_NORMAL, false});
    return focus(id);
}

bool WindowManager::focus(oreboot_window_id id) {
    auto target = windows_.find(id);
    if (target == windows_.end() || target->second.state == OREBOOT_WINDOW_CLOSED ||
        target->second.state == OREBOOT_WINDOW_MINIMIZED) {
        return false;
    }

    for (auto &[window_id, window] : windows_) {
        (void)window_id;
        window.focused = false;
    }

    target->second.focused = true;
    focused_ = id;
    return true;
}

bool WindowManager::minimize(oreboot_window_id id) {
    auto it = windows_.find(id);
    if (it == windows_.end() || it->second.state == OREBOOT_WINDOW_CLOSED) {
        return false;
    }

    it->second.state = OREBOOT_WINDOW_MINIMIZED;
    it->second.focused = false;
    if (focused_ == id) focused_.reset();
    return true;
}

bool WindowManager::close(oreboot_window_id id) {
    auto it = windows_.find(id);
    if (it == windows_.end()) return false;

    it->second.state = OREBOOT_WINDOW_CLOSED;
    it->second.focused = false;
    if (focused_ == id) focused_.reset();
    return true;
}

std::optional<Window> WindowManager::get(oreboot_window_id id) const {
    auto it = windows_.find(id);
    if (it == windows_.end()) return std::nullopt;
    return it->second;
}

std::optional<oreboot_window_id> WindowManager::focused_window() const {
    return focused_;
}

} // namespace oreboot::desktop
