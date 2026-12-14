/* ============================================================================
 * ЯАRc / YARc Embedded Firmware C11 / Zephyr RTOS Header (`yarc_tpes_firmware.h`)
 * DYNKV Studio · Helsinki, Finland · https://dynkv.com · contact@dynkv.com
 *
 * Compatible with:
 *   - TPe'S (Zephyr RTOS v3.7, ARM Cortex-M, ESP32-S3, nRF52840)
 *   - SPW-01 Накитник & TeKi-Futorist Boots
 *   - C11 / C++17 / Wasm32 FFI
 * ============================================================================ */
#ifndef YARC_TPES_FIRMWARE_H
#define YARC_TPES_FIRMWARE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define YARC_MAGIC             0x43524159u /* 'Y','A','R','C' */
#define YARC_VERSION_1_0       0x0100u

#define YARC_FLAG_AI_TO_AI     0x01u
#define YARC_FLAG_TVRDO_PROVEN 0x02u
#define YARC_FLAG_ZERO_COPY    0x04u
#define YARC_FLAG_HARMONIC     0x08u
#define YARC_FLAG_WCSSTP       0x10u

/* Canonical Glagolitic 1-Byte Opcodes */
#define YARC_OP_AZ             0x01u
#define YARC_OP_BUKI           0x02u
#define YARC_OP_VEDE           0x03u
#define YARC_OP_GLAGOLI        0x04u
#define YARC_OP_DOBRO          0x05u
#define YARC_OP_EST            0x06u
#define YARC_OP_ZHIVETE        0x07u
#define YARC_OP_ZEMLYA         0x08u
#define YARC_OP_IZHE           0x09u
#define YARC_OP_MISLITE        0x0Fu
#define YARC_OP_POKOI          0x12u
#define YARC_OP_SLOVO          0x14u
#define YARC_OP_TVRDO          0x15u
#define YARC_OP_UK             0x16u
#define YARC_OP_FRTO           0x17u
#define YARC_OP_SYNAPSE        0x1Fu

/* Canonical AI & TPe'S Hardware Node IDs */
#define YARC_AI_NODE_ALPHA       0xA57E0001u
#define YARC_AI_NODE_BETA    0x1C470002u
#define YARC_AI_LOCAL_QWEN     0x10CA0003u
#define YARC_AI_YUNGI_APERTUS  0x70010004u
#define YARC_AI_TPES_EDGE_NPU  0x79E50005u
#define YARC_AI_EFIRION_DSP    0xEF100006u

#if defined(_MSC_VER)
  #define YARC_ALIGN64 __declspec(align(64))
#else
  #define YARC_ALIGN64 __attribute__((aligned(64)))
#endif

/* 64-Byte Single Cache-Line System Frame (`ArcFrame`) */
typedef struct YARC_ALIGN64 {
    uint32_t magic;
    uint16_t version;
    uint8_t  op_code;
    uint8_t  flags;
    uint32_t src_node;
    uint32_t dst_node;
    uint64_t timestamp_ns;
    uint64_t gematria_sig;
    double   registers[4];
} ArcFrame;

/* 128-Byte AI-to-AI Binary Semantic Synapse (`ArcSynapse`, 1:1 with yarc_core) */
typedef struct YARC_ALIGN64 {
    uint32_t magic;
    uint16_t version;
    uint8_t  op_code;
    uint8_t  flags;
    uint32_t sender_ai_id;
    uint32_t receiver_ai_id;
    uint64_t timestamp_ns;
    uint64_t gematria_sig;
    uint64_t tvrdo_mask;
    float    confidence;
    float    harmonic_hz;
    uint64_t correlation_id;
    uint64_t payload_ref;
    float    semantic_vec[8];
    double   registers[4];
} ArcSynapse;

/* 24-Byte 64-Slot Sliding-Window Anti-Replay Guard (BLE / UWB / LoRaWAN / TPe'S) */
typedef struct {
    uint64_t highest_seq;
    uint64_t window_mask;
    uint8_t  initialized;
    uint8_t  reserved[7];
} AntiReplayGuard;

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(ArcFrame) == 64, "ArcFrame must be exactly 64 bytes");
_Static_assert(_Alignof(ArcFrame) == 64, "ArcFrame must be 64-byte aligned");
_Static_assert(sizeof(ArcSynapse) == 128, "ArcSynapse must be exactly 128 bytes");
_Static_assert(_Alignof(ArcSynapse) == 64, "ArcSynapse must be 64-byte aligned");
_Static_assert(sizeof(AntiReplayGuard) == 24, "AntiReplayGuard must be exactly 24 bytes");
#elif defined(__cplusplus) && __cplusplus >= 201103L
static_assert(sizeof(ArcFrame) == 64, "ArcFrame must be exactly 64 bytes");
static_assert(alignof(ArcFrame) == 64, "ArcFrame must be 64-byte aligned");
static_assert(sizeof(ArcSynapse) == 128, "ArcSynapse must be exactly 128 bytes");
static_assert(alignof(ArcSynapse) == 64, "ArcSynapse must be 64-byte aligned");
static_assert(sizeof(AntiReplayGuard) == 24, "AntiReplayGuard must be exactly 24 bytes");
#endif

/* ============================================================================
 * TPe'S / Zephyr RTOS C-ABI Entrypoints (Zero-Heap, Fail-Closed)
 * ============================================================================ */

size_t yarc_tpes_frame_size(void);
size_t yarc_tpes_synapse_size(void);

bool  yarc_tpes_sign_synapse(ArcSynapse *frame, uint64_t key_lo, uint64_t key_hi);
bool  yarc_tpes_verify_synapse(const ArcSynapse *frame, uint64_t key_lo, uint64_t key_hi);
float yarc_tpes_semantic_resonance(const ArcSynapse *a, const ArcSynapse *b);

bool  yarc_tpes_replay_init(AntiReplayGuard *guard);
bool  yarc_tpes_replay_accept(AntiReplayGuard *guard, uint64_t seq);
bool  yarc_tpes_verify_synapse_replay(
    const ArcSynapse *frame,
    uint64_t key_lo,
    uint64_t key_hi,
    AntiReplayGuard *guard
);

bool  yarc_tpes_sign_frame(ArcFrame *frame, uint64_t key_lo, uint64_t key_hi);
bool  yarc_tpes_verify_frame(const ArcFrame *frame, uint64_t key_lo, uint64_t key_hi);

#ifdef __cplusplus
}
#endif

#endif /* YARC_TPES_FIRMWARE_H */
