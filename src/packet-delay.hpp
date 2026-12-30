// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <cstdint>
#include <optional>

namespace gbe {
class PacketDelay {
    std::optional<int64_t> progress;
public:
    // OBS advances PTS by fps_den * track divisor per frame. In one second
    // the clock still advances by timebase_den ticks, even for 60000/1001.
    bool exceeded(int64_t frame_pts,uint32_t timebase_den,std::optional<int64_t> packet_pts) {
        if(packet_pts)progress=packet_pts;
        else if(!progress)progress=frame_pts;
        return frame_pts>*progress && uint64_t(frame_pts)-uint64_t(*progress)>uint64_t(timebase_den)*5;
    }
};
}
