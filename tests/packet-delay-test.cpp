// SPDX-License-Identifier: GPL-2.0-or-later
#include "packet-delay.hpp"
#include <cstdio>

int main() {
    gbe::PacketDelay delay;
    if(delay.exceeded(1001,60000,0)||delay.exceeded(1001,30000,0))return 1;
    // At 60/3 fps, the 100th frame interval is 300 ticks (exactly 5 s).
    if(delay.exceeded(300,60,0)||!delay.exceeded(303,60,0))return 2;
    if(delay.exceeded(299*1001,60000,0)||!delay.exceeded(300*1001,60000,0))return 3;
    gbe::PacketDelay empty;
    if(empty.exceeded(900,60,std::nullopt)||empty.exceeded(1200,60,std::nullopt)||
       !empty.exceeded(1202,60,std::nullopt))return 4;
    gbe::PacketDelay stalled;
    if(stalled.exceeded(0,60,std::nullopt)||stalled.exceeded(200,60,198)||
       stalled.exceeded(498,60,std::nullopt)||!stalled.exceeded(500,60,std::nullopt))return 5;
    if(delay.exceeded(0,60,1)||!delay.exceeded(INT64_MAX,60,INT64_MIN))return 6;
    std::puts("PASS OBS PTS delay: fractional rates, divided tracks, five-second boundary, missing and stalled packets");
}
