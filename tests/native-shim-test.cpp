// SPDX-License-Identifier: GPL-2.0-or-later
// Standalone check for the C++ side of the private ABI. This test replaces
// the Rust entrypoint with an inspecting caller, never the production backend.
#include "bridge.hpp"
#include <cassert>
#include <cstdio>
#include <cstring>

extern "C" int32_t gb_worker_run(const GbBackend* api) {
    using namespace gbe;
    void* ctx=api->ctx;
    assert(api->enumerate(ctx)==1);
    GbAdapter device{};
    assert(api->adapter(ctx,0,&device)==1);
    assert(device.index==3&&device.vendor==0x1002&&device.luid==0x1020304050607080ULL);
    assert(copy_text(device.identity)=="1002_13c0_1111_2_0");
    assert(api->adapter(ctx,2,&device)==0);
    assert(api->probe(ctx,0,0)==1&&api->probe(ctx,0,1)==1);
    assert(api->probe(ctx,0,2)==0&&copy_text(api->error(ctx))=="fixture AV1 unavailable");
    GbSettings settings{64,64,60000,1001,160,2,view("cbr"),view("balanced"),1,6,6,13};
    GbBytes header{};
    assert(api->open(ctx,0,2,&settings,&header)==0);
    assert(copy_text(api->error(ctx))=="Fixture refused AV1");
    assert(api->open(ctx,0,0,&settings,&header)==1);
    assert(header.len==4&&header.data[2]==255);
    std::vector<uint8_t> y(4096,16),uv(2048,128);
    assert(api->frame(ctx,1001,y.data(),uv.data())==1);
    GbPacket packet{};
    assert(api->next(ctx,&packet)==1);
    assert(packet.pts==1001&&packet.dts==1000&&packet.key==1);
    assert(packet.data.len==3&&packet.data.data[2]==255);
    assert(api->next(ctx,&packet)==0);
    assert(api->flush(ctx)==1);
    assert(api->next(ctx,&packet)==0);
    std::puts("PASS C++ backend ABI fixture, borrowed data, exception containment and flush (no Rust execution)");
    return 0;
}
