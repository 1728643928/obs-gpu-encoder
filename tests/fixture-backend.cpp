// SPDX-License-Identifier: GPL-2.0-or-later
// CPU-only backend for driving the real worker and its C ABI over stdin/stdout.
#include "backend.hpp"
#include <stdexcept>
namespace gbe {
const std::vector<Codec>& codecs() {
    static const std::vector<Codec> list={{"h264","",""},{"hevc","",""},{"av1","",""}};
    return list;
}
std::vector<Adapter> adapters() {
    return {{3,0x1002,0x13c0,0x1111,2,0,0x1020304050607080ULL,4096,
             "GPU \xe6\xa0\xb8\xe6\x98\xbe","1002_13c0_1111_2_0"}};
}
bool probe(const Adapter&,const Codec& c,std::string& reason) {
    if(c.id=="av1"){reason="fixture AV1 unavailable";return false;}
    return true;
}
Encoder::Encoder()=default;
Encoder::~Encoder()=default;
bool Encoder::open(const Adapter& a,const Codec& c,const Settings& s,std::string& error) {
    if(a.index!=3||s.width!=64||s.height!=64||s.fps_num!=60000||s.fps_den!=1001||
       s.keyint!=2||s.bitrate!=160||s.rate_control!="cbr"||s.quality!="balanced"||
       !s.full_range||s.colorspace!=6||s.primaries!=6||s.transfer!=13) {
        error="Settings differ";return false;
    }
    if(c.id=="av1")throw std::runtime_error("Fixture refused AV1");
    settings_=s;
    extra_={0,1,0xff,uint8_t(c.id=="hevc"?2:1)};
    return true;
}
bool Encoder::send(const uint8_t* y,int py,const uint8_t* uv,int puv,int64_t pts,std::string& error) {
    if(py!=64||puv!=64||y[0]!=16||y[4095]!=16||uv[0]!=128||uv[2047]!=128) {
        error="Unexpected planes";return false;
    }
    packets_.push_back({{0,0x80,0xff},pts,pts-1,true});
    return true;
}
bool Encoder::flush(std::string&){return true;}
bool Encoder::receive(Packet& out){
    if(packets_.empty())return false;
    out=std::move(packets_.front());packets_.pop_front();return true;
}
}
