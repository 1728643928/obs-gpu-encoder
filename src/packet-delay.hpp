// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include "bridge.h"
#include <optional>
namespace gbe {
class PacketDelay {
    GbDelay state{};
public:
    bool exceeded(int64_t frame_pts,uint32_t timebase_den,std::optional<int64_t> packet_pts) {
        return gb_delay(&state,frame_pts,timebase_den,packet_pts.has_value(),packet_pts.value_or(0))!=0;
    }
};
}
