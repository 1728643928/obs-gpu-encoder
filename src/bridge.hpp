// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include "backend.hpp"
#include "bridge.h"
#include <stdexcept>
#include <string_view>

namespace gbe {
inline GbBytes view(std::string_view s) {
    return {reinterpret_cast<const uint8_t*>(s.data()),s.size()};
}
inline GbBytes view(const char* s) {return view(std::string_view(s?s:""));}
inline GbBytes view(const std::vector<uint8_t>& bytes) {return {bytes.data(),bytes.size()};}
inline std::string copy_text(GbBytes s) {
    return s.len?std::string(reinterpret_cast<const char*>(s.data),s.len):std::string{};
}
inline GbAdapter view(const Adapter& a) {
    return {a.index,a.vendor,a.device,a.subsystem,a.revision,a.ordinal,
            a.luid,a.dedicated_bytes,view(a.name),view(a.identity)};
}
inline GbSettings view(const Settings& s) {
    return {s.width,s.height,s.fps_num,s.fps_den,s.bitrate,s.keyint,view(s.rate_control),
            view(s.quality),uint32_t(s.full_range),s.colorspace,s.primaries,s.transfer};
}
inline void check_rust(char* error) {
    if(!error)return;
    std::unique_ptr<char,decltype(&gb_error_free)> owned(error,gb_error_free);
    throw std::runtime_error(owned.get());
}
}
