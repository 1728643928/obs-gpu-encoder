// SPDX-License-Identifier: GPL-2.0-or-later
// Rust owns the GBE1 stream and session. This file adapts the native encoder
// to its borrowed byte views. A single native context lives for one worker.
#include "bridge.hpp"
#ifndef GBE_TEST_BACKEND
#define NOMINMAX
#include <windows.h>
extern "C" {
#include <libavutil/log.h>
}
#endif

namespace {
using namespace gbe;
struct Backend {
    std::vector<Adapter> devices;
    Encoder encoder;
    Packet packet;
    std::string error;
    int width=0;
};

template<typename F>
int32_t guarded(void* ctx,int32_t failed,F fn) noexcept {
    auto& b=*static_cast<Backend*>(ctx);
    b.error.clear();
    try {return fn(b);}
    catch(const std::exception& e) {
        try {b.error=e.what();} catch(...) {}
    } catch(...) {}
    return failed;
}

int32_t enumerate(void* ctx) noexcept {
    return guarded(ctx,-1,[](Backend& b) {
        b.devices=adapters();
        return int32_t(b.devices.size());
    });
}
int32_t adapter(void* ctx,size_t index,GbAdapter* out) noexcept {
    return guarded(ctx,0,[&](Backend& b) {
        *out=view(b.devices.at(index));
        return 1;
    });
}
const Codec& codec_at(size_t i) {
    static const char* const ids[]={"h264","hevc","av1"};
    const auto& codec=codecs().at(i);
    if(i>=3||codec.id!=ids[i])throw std::runtime_error("Unexpected codec order");
    return codec;
}
int32_t probe_codec(void* ctx,size_t index,size_t codec) noexcept {
    return guarded(ctx,0,[&](Backend& b) {
        return probe(b.devices.at(index),codec_at(codec),b.error)?1:0;
    });
}
int32_t open_encoder(void* ctx,size_t index,size_t codec,const GbSettings* in,GbBytes* header) noexcept {
    return guarded(ctx,0,[&](Backend& b) {
        Settings s{in->width,in->height,in->fps_num,in->fps_den,in->bitrate,in->keyint,
                   copy_text(in->rc),copy_text(in->quality),in->full!=0,
                   in->colorspace,in->primaries,in->transfer};
        if(!b.encoder.open(b.devices.at(index),codec_at(codec),s,b.error))return 0;
        b.width=s.width;
        *header=view(b.encoder.header());
        return 1;
    });
}
int32_t submit(void* ctx,int64_t pts,const uint8_t* y,const uint8_t* uv) noexcept {
    return guarded(ctx,0,[&](Backend& b) {
        return b.encoder.send(y,b.width,uv,b.width,pts,b.error)?1:0;
    });
}
int32_t flush(void* ctx) noexcept {
    return guarded(ctx,0,[](Backend& b) {return b.encoder.flush(b.error)?1:0;});
}
int32_t next_packet(void* ctx,GbPacket* out) noexcept {
    return guarded(ctx,-1,[&](Backend& b) {
        if(!b.encoder.receive(b.packet))return 0;
        *out={view(b.packet.bytes),b.packet.pts,b.packet.dts,uint32_t(b.packet.key)};
        return 1;
    });
}
GbBytes last_error(void* ctx) noexcept {return view(static_cast<Backend*>(ctx)->error);}
}

int main() {
#ifndef GBE_TEST_BACKEND
    av_log_set_level(AV_LOG_ERROR);
    SetErrorMode(SEM_FAILCRITICALERRORS|SEM_NOGPFAULTERRORBOX);
#endif
    try {
        Backend native;
        const GbBackend api{&native,enumerate,adapter,probe_codec,open_encoder,submit,flush,next_packet,last_error};
        return gb_worker_run(&api);
    } catch(...) {return 2;}
}
