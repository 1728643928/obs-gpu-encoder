// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <stdint.h>
#include <stddef.h>

// Private C ABI shared by the two binaries and rust/ffi.rs. No STL, COM or
// Rust objects cross by value. Nonempty views must be valid for their length.
// Input views are borrowed for one call. Callback outputs live until the next
// call on the same context. All callbacks are synchronous and must not throw.
#ifdef __cplusplus
extern "C" {
#endif

typedef struct { const uint8_t *data; size_t len; } GbBytes;
typedef struct {
    uint32_t index, vendor, device, subsystem, revision, ordinal;
    uint64_t luid, dedicated;
    GbBytes name, identity;
} GbAdapter;
typedef struct {
    int32_t width, height, fps_num, fps_den, bitrate, keyint;
    GbBytes rc, quality;
    uint32_t full;
    int32_t colorspace, primaries, transfer;
} GbSettings;
typedef struct {
    GbBytes data;
    int64_t pts, dts;
    uint32_t key;
} GbPacket;
typedef struct { GbAdapter adapter; uint32_t mask; GbBytes reasons[3]; } GbCapability;

// Slot numbers refer to the filtered adapter list. Codec order is H.264,
// HEVC, AV1. Return 1 for success, 0 for failure unless otherwise indicated.
typedef struct {
    void *ctx;
    int32_t (*enumerate)(void *); // count or -1
    int32_t (*adapter)(void *, size_t, GbAdapter *);
    int32_t (*probe)(void *, size_t, size_t);
    int32_t (*open)(void *, size_t, size_t, const GbSettings *, GbBytes *);
    int32_t (*frame)(void *, int64_t, const uint8_t *, const uint8_t *);
    int32_t (*flush)(void *);
    int32_t (*next)(void *, GbPacket *); // 1 packet, 0 empty, -1 failure
    GbBytes (*error)(void *);
} GbBackend;
int32_t gb_worker_run(const GbBackend *);

// Channel reply kinds: 10 = success, 11 = GBE1 failure, 0 = transport error text.
// Its context outlives the client. A client is only used by one caller at a time.
typedef struct {
    void *ctx;
    uint32_t (*exchange)(void *, uint32_t, GbBytes, uint32_t, GbBytes *);
} GbTransport;
typedef int32_t (*GbEmit)(void *, const GbCapability *);
typedef struct GbClient GbClient;
// char* results are null on success. Only gb_error_free may free an error.
void gb_error_free(char *);
char *gb_discover(GbTransport, void *, GbEmit);
char *gb_client_open(GbTransport, const GbAdapter *, GbBytes, const GbSettings *,
                     GbClient **, GbBytes *header);
void gb_client_close(GbClient *);
char *gb_client_send(GbClient *, const uint8_t *, int32_t, const uint8_t *, int32_t, int64_t);
char *gb_client_flush(GbClient *);
// Header lives until close. Packet data lives until the next receive or close.
int32_t gb_client_receive(GbClient *, GbPacket *);
uint32_t gb_client_count(const GbClient *);

typedef struct { int64_t progress; uint32_t initialized, reserved; } GbDelay;
int32_t gb_delay(GbDelay *, int64_t frame, uint32_t ticks, int32_t has_packet, int64_t pts);
int32_t gb_candidate(int32_t software, int32_t known, uint32_t flags);
int32_t gb_enhanced_output(GbBytes name);
typedef struct { GbBytes identity, codec; } GbBinding;
typedef struct {
    GbBytes selected, codec, rc, quality;
    int64_t bitrate, keyint;
    int32_t hdr;
} GbTrack;
typedef struct {
    size_t binding;
    int64_t keyint;
    GbBytes rc, quality; // static strings
} GbPlan;
char *gb_plan_track(const GbBinding *, size_t, const GbTrack *, GbPlan *);

#ifdef __cplusplus
}
static_assert(sizeof(void*)==8 && sizeof(GbBytes)==16 && sizeof(GbAdapter)==72);
static_assert(sizeof(GbSettings)==72 && offsetof(GbSettings,full)==56);
static_assert(sizeof(GbPacket)==40 && sizeof(GbCapability)==128);
static_assert(sizeof(GbBackend)==72 && sizeof(GbTransport)==16 && sizeof(GbDelay)==16);
static_assert(sizeof(GbBinding)==32 && sizeof(GbTrack)==88 && sizeof(GbPlan)==48);
#endif
