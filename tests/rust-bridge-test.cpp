// SPDX-License-Identifier: GPL-2.0-or-later
// Rust client -> original C++ codec, with no OBS, FFmpeg, GPU or network.
#include "bridge.hpp"
#include "protocol.hpp"
#include <array>
#include <cassert>
#include <cstdio>

using namespace gbe;
struct Loopback {
    Adapter device{3,0x1002,0x13c0,7,2,0,3344,4096,"GPU","id3"};
    Settings settings;
    wire::Bytes bytes;
    unsigned sent=0,stops=0;
    bool fail=false,timeout_frame=false;
    Loopback(){settings.width=settings.height=64;settings.fps_den=1001;settings.fps_num=60000;}
    static uint32_t exchange(void* raw,uint32_t kind,GbBytes data,uint32_t timeout,GbBytes* result) noexcept {
        auto& self=*static_cast<Loopback*>(raw);
        try {
            auto& b=self.bytes;
            b.clear();
            if(kind==wire::Probe){
                assert(!data.len&&timeout==20000);
                wire::put(b,1u);wire::put_adapter(b,self.device);wire::put(b,3u);
                wire::text(b,"");wire::text(b,"");wire::text(b,"no AV1");
            }else if(kind==wire::Init){
                assert(timeout==15000);
                wire::Bytes ref;wire::put_adapter(ref,self.device);wire::text(ref,"h264");
                wire::put_settings(ref,self.settings);
                assert(data.len==ref.size()&&!std::memcmp(data.data,ref.data(),ref.size()));
                if(self.fail) {wire::text(b,"driver refused init");*result=view(b);return wire::Failure;}
                wire::put(b,3u);b.insert(b.end(),{0,1,255});
            }else if(kind==wire::Frame){
                assert(data.len==8+64*96&&timeout==8000);
                if(self.timeout_frame){*result=view("Encoding worker timed out");return 0;}
                int64_t pts;std::memcpy(&pts,data.data,8);
                assert(pts==int64_t(++self.sent)*1001);
                for(size_t i=8;i<data.len;++i)assert(data.data[i]==(i<4104?16:128));
                wire::put(b,self.sent==1?0u:2u);
                if(self.sent==2)for(int64_t t:{1001,2002}) {
                    wire::put(b,t);wire::put(b,t-1);wire::put(b,uint32_t(t==1001));
                    wire::put(b,2u);b.insert(b.end(),{1,2});
                }
            }else if(kind==wire::Flush){
                assert(!data.len&&timeout==8000);wire::put(b,0u);
            }else if(kind==wire::Stop){
                assert(!data.len&&timeout==1000);++self.stops;
            }else return 0;
            *result=view(b);return wire::Result;
        }catch(...) {return 0;}
    }
};
static int32_t collect(void* ctx,const GbCapability* c) noexcept {
    assert(c->adapter.luid==3344&&c->mask==3&&copy_text(c->reasons[2])=="no AV1");
    ++*static_cast<int*>(ctx);return 1;
}
int main() {
    Loopback loop;
    GbTransport channel{&loop,Loopback::exchange};
    int emitted=0;
    check_rust(gb_discover(channel,&emitted,collect));
    assert(emitted==1);
    GbClient* client=nullptr;GbBytes header{};
    auto a=view(loop.device);auto s=view(loop.settings);
    loop.fail=true;
    auto error=gb_client_open(channel,&a,view("h264"),&s,&client,&header);
    assert(!client&&error&&std::strcmp(error,"driver refused init")==0);
    gb_error_free(error);
    loop.fail=false;
    check_rust(gb_client_open(channel,&a,view("h264"),&s,&client,&header));
    assert(header.len==3&&header.data[2]==255);
    std::array<uint8_t,68*64> y{};
    std::array<uint8_t,72*32> uv{};
    for(int n=0;n<64;++n)std::memset(y.data()+68*n,16,64);
    for(int n=0;n<32;++n)std::memset(uv.data()+72*n,128,64);
    GbPacket p{};
    error=gb_client_send(client,y.data(),63,uv.data(),72,0);
    assert(error&&loop.sent==0);gb_error_free(error);
    check_rust(gb_client_send(client,y.data(),68,uv.data(),72,1001));
    assert(!gb_client_receive(client,&p));
    check_rust(gb_client_send(client,y.data(),68,uv.data(),72,2002));
    assert(gb_client_count(client)==2&&header.data[2]==255);
    assert(gb_client_receive(client,&p)&&p.pts==1001&&p.dts==1000&&p.key&&p.data.len==2);
    assert(gb_client_receive(client,&p)&&p.pts==2002&&!p.key);
    check_rust(gb_client_flush(client));
    assert(!gb_client_receive(client,&p));
    gb_client_close(client);
    assert(loop.stops==1);
    // A timeout poisons the stream. Neither flush nor close should retry I/O.
    loop.timeout_frame=true;
    check_rust(gb_client_open(channel,&a,view("h264"),&s,&client,&header));
    error=gb_client_send(client,y.data(),68,uv.data(),72,1001);
    assert(error&&std::strcmp(error,"Encoding worker timed out")==0);
    gb_error_free(error);
    error=gb_client_flush(client);
    assert(error&&std::strcmp(error,"Worker channel unavailable")==0);
    gb_error_free(error);
    gb_client_close(client);
    assert(loop.stops==1);
    assert(!gb_enhanced_output(view("adv_stream"))&&!gb_enhanced_output(view("simple_stream")));
    assert(gb_enhanced_output(view("rtmp multitrack video")));
    GbBinding bindings[]={{view("wrong"),view("h264")},{view("id3"),view("h264")}};
    GbTrack t{view("id3"),view("h264"),view("CBR"),view("fast"),160,0,0};
    GbPlan plan{};
    check_rust(gb_plan_track(bindings,2,&t,&plan));
    assert(plan.binding==1&&copy_text(plan.rc)=="cbr"&&copy_text(plan.quality)=="balanced"&&plan.keyint==2);
    t.hdr=1;error=gb_plan_track(bindings,2,&t,&plan);
    assert(error);gb_error_free(error);
    std::puts("PASS native ABI, Rust client/C++ GBE1, lifetime, NV12 padding, track mapping and shutdown");
}
