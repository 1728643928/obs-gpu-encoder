// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include "bridge.h"
namespace gbe {
struct AdapterType {
    bool known=false;
    uint32_t flags=0;
};
inline bool encoding_candidate(bool dxgi_software,AdapterType type) {
    return gb_candidate(dxgi_software,type.known,type.flags)!=0;
}
}
