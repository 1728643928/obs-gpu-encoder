// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <cstdint>
namespace gbe { namespace wire {
constexpr uint32_t magic=0x31454247;
constexpr uint32_t limit=128*1024*1024;
enum Kind:uint32_t {Probe=1,Init=2,Frame=3,Flush=4,Stop=5,Result=10,Failure=11};
struct Header {uint32_t magic_value=magic,kind=0,length=0,reserved=0;};
static_assert(sizeof(Header)==16);
} }
