//! Zero-Copy Универсален Мост `ArcFrame` (64 B) & Ултра-Бърз AI ↔ AI Протокол `ArcSynapse` (128 B).
//! v1.0.0 Fail-Closed Hardened Edition:
//! - RFC-верифициран ключов `SipHash-2-4` MAC с 128-битов ключ + глаголическа гематрия, покриващ ВСИЧКИ 128 B полета.
//! - Константно-времева проверка (`constant_time_eq_u64`), елиминираща timing side-channel атаки.
//! - RFC 6479 64-слотов плъзгащ се прозорец `AntiReplayGuard` (обновяван стриктно СЛЕД MAC проверка).
//! - Пълна `NaN`/`Inf` Fail-Closed защита върху `confidence`, `harmonic_hz`, `semantic_vec[0..8]` и `registers[0..4]`.
//! - 3-домейнна изолация: Домейн A (`SHUMo'Lily`/`EfirioN DSP`), Домейн B (`WCSSTP` 128 B), Домейн C (`PERIFERIS Smartwear` Core).

use crate::glyph::YarcOp;
use std::cell::UnsafeCell;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const YARC_MAGIC: u32 = 0x4352_4159; // 'Y','A','R','C'
pub const YARC_VERSION_1_0: u16 = 0x0100;

// Битови флагове за ArcFrame / ArcSynapse
pub const FLAG_AI_TO_AI: u8 = 0b0000_0001;
pub const FLAG_TVRDO_PROVEN: u8 = 0b0000_0010;
pub const FLAG_ZERO_COPY: u8 = 0b0000_0100;
pub const FLAG_HARMONIC_SYNC: u8 = 0b0000_1000;
pub const FLAG_WCSSTP_VERIFIED: u8 = 0b0001_0000;

// Домейн-разделящи префикси за SipHash-2-4 MAC
const DOMAIN_SYNA: u64 = 0x5359_4E41_2C00_0100; // 'SYNA' + U+2C00 + v1.0
const DOMAIN_FRAM: u64 = 0x4652_414D_2C00_0100; // 'FRAM' + U+2C00 + v1.0

// Дефолтен локален сесиен ключ за вътрешни тестове/бенчмаркове (в продукция се подава от GDCiP/HKDF)
pub const DEFAULT_SESSION_KEY_LO: u64 = 0xD1D0_17E8_A57E_2C00;
pub const DEFAULT_SESSION_KEY_HI: u64 = 0x9E37_79B9_7F4A_7C15;

// Канонични AI & Системни възли
pub const AI_NODE_ALPHA: u32 = 0xA57E_0001;
pub const AI_NODE_BETA: u32 = 0x1C47_0002;
pub const AI_LOCAL_QWEN: u32 = 0x10CA_0003;
pub const AI_WORKER_APERTUS: u32 = 0x7001_0004;
pub const AI_TPES_EDGE_NPU: u32 = 0x79E5_0005;
pub const AI_EFIRION_DSP: u32 = 0xEF10_0006;

/// Константно-времево сравнение на 64-битови MAC подписи (анти-timing side-channel).
#[inline(never)]
pub fn constant_time_eq_u64(a: u64, b: u64) -> bool {
    let diff = black_box(a) ^ black_box(b);
    black_box(diff) == 0
}

/// Пълна, RFC-съвместима реализация на SipHash-2-4 (Aumasson & Bernstein) без външни зависимости.
#[derive(Clone, Copy)]
pub struct SipHasher24 {
    v0: u64,
    v1: u64,
    v2: u64,
    v3: u64,
}

impl SipHasher24 {
    #[inline(always)]
    pub fn new(k0: u64, k1: u64) -> Self {
        Self {
            v0: 0x736f_6d65_7073_6575 ^ k0,
            v1: 0x646f_7261_6e64_6f6d ^ k1,
            v2: 0x6c79_6765_6e65_7261 ^ k0,
            v3: 0x7465_6462_7974_6573 ^ k1,
        }
    }

    #[inline(always)]
    fn sipround(&mut self) {
        self.v0 = self.v0.wrapping_add(self.v1);
        self.v1 = self.v1.rotate_left(13) ^ self.v0;
        self.v0 = self.v0.rotate_left(32);
        self.v2 = self.v2.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(16) ^ self.v2;
        self.v0 = self.v0.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(21) ^ self.v0;
        self.v2 = self.v2.wrapping_add(self.v1);
        self.v1 = self.v1.rotate_left(17) ^ self.v2;
        self.v2 = self.v2.rotate_left(32);
    }

    #[inline(always)]
    pub fn absorb_u64(&mut self, m: u64) {
        self.v3 ^= m;
        self.sipround();
        self.sipround();
        self.v0 ^= m;
    }

    #[inline(always)]
    pub fn finish(mut self, total_bytes: u64) -> u64 {
        let b = (total_bytes & 0xff) << 56;
        self.absorb_u64(b);
        self.v2 ^= 0xff;
        self.sipround();
        self.sipround();
        self.sipround();
        self.sipround();
        self.v0 ^ self.v1 ^ self.v2 ^ self.v3
    }
}

/// 64-слотов плъзгащ се Anti-Replay прозорец (RFC 6479) — защита срещу replay атаки.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct AntiReplayGuard {
    pub max_seq: u64,
    pub bitmap: u64,
    pub initialized: u64,
}

impl AntiReplayGuard {
    pub const fn new() -> Self {
        Self { max_seq: 0, bitmap: 0, initialized: 0 }
    }

    #[inline(always)]
    pub fn check_and_accept(&mut self, seq: u64) -> bool {
        if seq == 0 {
            return false;
        }
        if self.initialized == 0 {
            self.max_seq = seq;
            self.bitmap = 1;
            self.initialized = 1;
            return true;
        }
        if seq > self.max_seq {
            let shift = seq - self.max_seq;
            if shift >= 64 {
                self.bitmap = 1;
            } else {
                self.bitmap = (self.bitmap << shift) | 1;
            }
            self.max_seq = seq;
            true
        } else {
            let delta = self.max_seq - seq;
            if delta >= 64 {
                return false;
            }
            let mask = 1u64 << delta;
            if (self.bitmap & mask) != 0 {
                return false;
            }
            self.bitmap |= mask;
            true
        }
    }
}

/// Универсален 64-байтов Zero-Copy системен кадър (`ArcFrame`).
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
pub struct ArcFrame {
    pub magic: u32,
    pub version: u16,
    pub op_code: u8,
    pub flags: u8,
    pub src_node: u32,
    pub dst_node: u32,
    pub timestamp_ns: u64,
    pub gematria_sig: u64,
    pub registers: [f64; 4],
}

impl ArcFrame {
    #[inline(always)]
    pub fn compute_mac(&self, key_lo: u64, key_hi: u64) -> Option<u64> {
        let gem = YarcOp::from_opcode(self.op_code)?.gematria() as u64;
        let mut h = SipHasher24::new(key_lo ^ gem, key_hi ^ DOMAIN_FRAM);
        let hdr0 = (self.magic as u64)
            | ((self.version as u64) << 32)
            | ((self.op_code as u64) << 48)
            | ((self.flags as u64) << 56);
        let nodes = (self.src_node as u64) | ((self.dst_node as u64) << 32);
        h.absorb_u64(hdr0);
        h.absorb_u64(nodes);
        h.absorb_u64(self.timestamp_ns);
        for &r in &self.registers {
            h.absorb_u64(r.to_bits());
        }
        Some(h.finish(56))
    }

    #[inline(always)]
    pub fn verify_keyed(&self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        if !self.registers.iter().all(|r| r.is_finite()) {
            return false;
        }
        match self.compute_mac(key_lo, key_hi) {
            Some(expected) => constant_time_eq_u64(self.gematria_sig, expected),
            None => false,
        }
    }
}

/// Ултра-бърз 128-байтов AI ↔ AI Семантичен Синапс (`ArcSynapse`).
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
pub struct ArcSynapse {
    // --- Кеш-линия 0 (64 B): Заглавие, Маршрутизация и `Ⱅ` Сертификат ---
    pub magic: u32,          // [0..4]
    pub version: u16,        // [4..6]
    pub op_code: u8,         // [6..7]
    pub flags: u8,           // [7..8]
    pub sender_ai_id: u32,   // [8..12]
    pub receiver_ai_id: u32, // [12..16]
    pub timestamp_ns: u64,   // [16..24]
    pub gematria_sig: u64,   // [24..32] (Ключов SipHash-2-4 MAC върху останалите 120 байта)
    pub tvrdo_mask: u64,     // [32..40]
    pub confidence: f32,     // [40..44]
    pub harmonic_hz: f32,    // [44..48]
    pub correlation_id: u64, // [48..56]
    pub payload_ref: u64,    // [56..64]
    // --- Кеш-линия 1 (64 B): 8D Невронен Семантичен Вектор + 4× f64 Регистъра ---
    pub semantic_vec: [f32; 8], // [64..96]
    pub registers: [f64; 4],    // [96..128]
}

const _: () = assert!(std::mem::size_of::<ArcFrame>() == 64);
const _: () = assert!(std::mem::align_of::<ArcFrame>() == 64);
const _: () = assert!(std::mem::size_of::<ArcSynapse>() == 128);
const _: () = assert!(std::mem::align_of::<ArcSynapse>() == 64);

impl Default for ArcSynapse {
    fn default() -> Self {
        Self {
            magic: YARC_MAGIC,
            version: YARC_VERSION_1_0,
            op_code: YarcOp::Synapse as u8,
            flags: FLAG_AI_TO_AI | FLAG_ZERO_COPY,
            sender_ai_id: 0,
            receiver_ai_id: 0,
            timestamp_ns: 0,
            gematria_sig: 0,
            tvrdo_mask: 0,
            confidence: 0.0,
            harmonic_hz: 432.0,
            correlation_id: 0,
            payload_ref: 0,
            semantic_vec: [0.0; 8],
            registers: [0.0; 4],
        }
    }
}

impl ArcSynapse {
    /// Създава и подписва 128-байтов AI↔AI синапс с явен 128-битов сесиен ключ (SipHash-2-4 + Гематрия).
    #[inline(always)]
    pub fn new_signed_keyed(
        op: YarcOp,
        sender_ai_id: u32,
        receiver_ai_id: u32,
        timestamp_ns: u64,
        tvrdo_mask: u64,
        confidence: f32,
        semantic_vec: [f32; 8],
        registers: [f64; 4],
        key_lo: u64,
        key_hi: u64,
    ) -> Self {
        let corr = timestamp_ns.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((sender_ai_id as u64) << 32) ^ (receiver_ai_id as u64);
        let mut frame = Self {
            magic: YARC_MAGIC,
            version: YARC_VERSION_1_0,
            op_code: op as u8,
            flags: FLAG_AI_TO_AI | FLAG_TVRDO_PROVEN | FLAG_ZERO_COPY | FLAG_HARMONIC_SYNC,
            sender_ai_id,
            receiver_ai_id,
            timestamp_ns,
            gematria_sig: 0,
            tvrdo_mask,
            confidence,
            harmonic_hz: 432.0,
            correlation_id: corr,
            payload_ref: 0,
            semantic_vec,
            registers,
        };
        frame.gematria_sig = frame.compute_keyed_mac(key_lo, key_hi).unwrap_or(0);
        frame
    }

    /// Удобен конструктор със стандартния сесиен ключ (обратна съвместимост с v0.2/v0.3).
    #[inline(always)]
    pub fn new_signed(
        op: YarcOp,
        sender_ai_id: u32,
        receiver_ai_id: u32,
        timestamp_ns: u64,
        tvrdo_mask: u64,
        confidence: f32,
        semantic_vec: [f32; 8],
        registers: [f64; 4],
    ) -> Self {
        Self::new_signed_keyed(
            op,
            sender_ai_id,
            receiver_ai_id,
            timestamp_ns,
            tvrdo_mask,
            confidence,
            semantic_vec,
            registers,
            DEFAULT_SESSION_KEY_LO,
            DEFAULT_SESSION_KEY_HI,
        )
    }

    /// Пълен 120-байтов ключов SipHash-2-4 MAC (покрива ВСИЧКИ полета: хедър, флагове, 8D вектор, 4 регистъра, payload_ref).
    #[inline(always)]
    pub fn compute_keyed_mac(&self, key_lo: u64, key_hi: u64) -> Option<u64> {
        let gem = YarcOp::from_opcode(self.op_code)?.gematria() as u64;
        let mut h = SipHasher24::new(key_lo ^ gem, key_hi ^ DOMAIN_SYNA);
        let hdr0 = (self.magic as u64)
            | ((self.version as u64) << 32)
            | ((self.op_code as u64) << 48)
            | ((self.flags as u64) << 56);
        let ids = (self.sender_ai_id as u64) | ((self.receiver_ai_id as u64) << 32);
        let conf_hz = (self.confidence.to_bits() as u64) | ((self.harmonic_hz.to_bits() as u64) << 32);

        h.absorb_u64(hdr0);
        h.absorb_u64(ids);
        h.absorb_u64(self.timestamp_ns);
        h.absorb_u64(self.tvrdo_mask);
        h.absorb_u64(conf_hz);
        h.absorb_u64(self.correlation_id);
        h.absorb_u64(self.payload_ref);

        // Всички 8 елемента на semantic_vec (4× u64 двойки)
        let mut i = 0;
        while i < 8 {
            let pair = (self.semantic_vec[i].to_bits() as u64)
                | ((self.semantic_vec[i + 1].to_bits() as u64) << 32);
            h.absorb_u64(pair);
            i += 2;
        }
        // Всички 4 регистъра
        for &r in &self.registers {
            h.absorb_u64(r.to_bits());
        }
        Some(h.finish(120))
    }

    /// Fail-Closed ключова верификация (Magic + Version + Valid OpCode + `Ⱅ` Mask + NaN/Inf Shield + Constant-Time SipHash-2-4 MAC).
    #[inline(always)]
    pub fn verify_keyed(&self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        if (self.flags & FLAG_TVRDO_PROVEN) == 0 || self.tvrdo_mask == 0 {
            return false;
        }
        if !self.confidence.is_finite() || self.confidence < 0.0 || self.confidence > 1.0 {
            return false;
        }
        if !self.harmonic_hz.is_finite() || self.harmonic_hz < 0.0 {
            return false;
        }
        if !self.semantic_vec.iter().all(|v| v.is_finite()) {
            return false;
        }
        if !self.registers.iter().all(|r| r.is_finite()) {
            return false;
        }
        match self.compute_keyed_mac(key_lo, key_hi) {
            Some(expected) => constant_time_eq_u64(self.gematria_sig, expected),
            None => false,
        }
    }

    #[inline(always)]
    pub fn verify_fast(&self) -> bool {
        self.verify_keyed(DEFAULT_SESSION_KEY_LO, DEFAULT_SESSION_KEY_HI)
    }

    /// Верифицира ключа И Anti-Replay прозореца (прозорецът се обновява СТРИКТНО СЛЕД валиден MAC!).
    #[inline(always)]
    pub fn verify_keyed_with_replay(
        &self,
        key_lo: u64,
        key_hi: u64,
        replay: &mut AntiReplayGuard,
    ) -> bool {
        if !self.verify_keyed(key_lo, key_hi) {
            return false;
        }
        replay.check_and_accept(self.timestamp_ns)
    }

    /// Изчислява 8D косинусов семантичен резонанс с NaN/Inf защита и clamping в [-1.0, 1.0].
    #[inline(always)]
    pub fn semantic_resonance(&self, other: &Self) -> f32 {
        let mut dot = 0.0f32;
        let mut na = 0.0f32;
        let mut nb = 0.0f32;
        let mut i = 0;
        while i < 8 {
            let a = self.semantic_vec[i];
            let b = other.semantic_vec[i];
            if !a.is_finite() || !b.is_finite() {
                return 0.0;
            }
            dot += a * b;
            na += a * a;
            nb += b * b;
            i += 1;
        }
        let denom = (na * nb).sqrt();
        if denom.is_finite() && denom > 1e-12 {
            (dot / denom).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }
}

#[repr(align(64))]
struct CachePaddedAtomic {
    val: AtomicUsize,
}

/// Wait-Free Lock-Free SPSC Ring Buffer за ултра-бърз Zero-Copy AI ↔ AI обмен (`ArcBus`).
/// ЗАБЕЛЕЖКА ЗА БЕЗОПАСНОСТ: SPSC инвариантът изисква най-много 1 producer и 1 consumer едновременно
/// (за многонишков достъп в `yarc-bridge` шината се обвива в `Mutex<ArcBus<N>>`!).
pub struct ArcBus<const N: usize> {
    head: CachePaddedAtomic,
    tail: CachePaddedAtomic,
    ring: UnsafeCell<[ArcSynapse; N]>,
}

unsafe impl<const N: usize> Send for ArcBus<N> {}
unsafe impl<const N: usize> Sync for ArcBus<N> {}

impl<const N: usize> ArcBus<N> {
    pub fn new() -> Self {
        assert!(N.is_power_of_two() && N >= 2, "Размерът N на ArcBus трябва да е степен на 2!");
        Self {
            head: CachePaddedAtomic { val: AtomicUsize::new(0) },
            tail: CachePaddedAtomic { val: AtomicUsize::new(0) },
            ring: UnsafeCell::new([ArcSynapse::default(); N]),
        }
    }

    #[inline(always)]
    pub fn try_push(&self, frame: ArcSynapse) -> bool {
        let mask = N - 1;
        let tail = self.tail.val.load(Ordering::Relaxed);
        let head = self.head.val.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= N {
            return false;
        }
        unsafe {
            let slots = &mut *self.ring.get();
            *slots.get_unchecked_mut(tail & mask) = frame;
        }
        self.tail.val.store(tail.wrapping_add(1), Ordering::Release);
        true
    }

    #[inline(always)]
    pub fn try_pop(&self) -> Option<ArcSynapse> {
        let mask = N - 1;
        let head = self.head.val.load(Ordering::Relaxed);
        let tail = self.tail.val.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let frame = unsafe {
            let slots = &*self.ring.get();
            *slots.get_unchecked(head & mask)
        };
        self.head.val.store(head.wrapping_add(1), Ordering::Release);
        Some(frame)
    }

    #[inline(always)]
    pub fn try_pop_verified(&self) -> Option<Result<ArcSynapse, &'static str>> {
        self.try_pop().map(|f| {
            if f.verify_fast() {
                Ok(f)
            } else {
                Err("FAIL-CLOSED [ArcSynapse SipHash-2-4]: Отхвърлен компрометиран или неподписан AI↔AI кадър!")
            }
        })
    }
}

pub fn generate_c_header() -> &'static str {
    r#"/* ============================================================================
 * ЯАRc / YARc v1.0 Universal Zero-Copy Bridge & AI-to-AI Protocol Header
 * Auto-generated by yarcc v1.0.0 — DYNKV Studio · Helsinki · 2026
 * Security: Keyed SipHash-2-4 MAC (120B coverage) + RFC 6479 Anti-Replay + NaN Shield
 * Compatible with: C11/C++17, Zephyr RTOS (TPe'S), Kotlin JNI, Python ctypes, Wasm32
 * ============================================================================ */
#ifndef YARC_BRIDGE_H
#define YARC_BRIDGE_H

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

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

#define YARC_OP_AZ             0x01u
#define YARC_OP_BUKI           0x02u
#define YARC_OP_VEDE           0x03u
#define YARC_OP_GLAGOLI        0x04u
#define YARC_OP_DOBRO          0x05u
#define YARC_OP_MISLITE        0x0Fu
#define YARC_OP_SLOVO          0x14u
#define YARC_OP_TVRDO          0x15u
#define YARC_OP_SYNAPSE        0x1Fu

#define YARC_AI_NODE_ALPHA       0xA57E0001u
#define YARC_AI_NODE_BETA    0x1C470002u
#define YARC_AI_LOCAL_QWEN     0x10CA0003u
#define YARC_AI_WORKER_APERTUS 0x70010004u
#define YARC_AI_TPES_EDGE_NPU  0x79E50005u
#define YARC_AI_EFIRION_DSP    0xEF100006u

#if defined(_MSC_VER)
  #define YARC_ALIGN64 __declspec(align(64))
#else
  #define YARC_ALIGN64 __attribute__((aligned(64)))
#endif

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

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(ArcFrame) == 64, "ArcFrame must be exactly 64 bytes");
_Static_assert(_Alignof(ArcFrame) == 64, "ArcFrame must be 64-byte aligned");
_Static_assert(sizeof(ArcSynapse) == 128, "ArcSynapse must be exactly 128 bytes");
_Static_assert(_Alignof(ArcSynapse) == 64, "ArcSynapse must be 64-byte aligned");
#endif

size_t yarc_arc_execute_batch(const double* in_ptr, double* out_ptr, size_t len);
bool   yarc_c_sign_synapse(ArcSynapse* frame, uint64_t key_lo, uint64_t key_hi);
bool   yarc_c_verify_synapse(const ArcSynapse* frame, uint64_t key_lo, uint64_t key_hi);
float  yarc_c_semantic_resonance(const ArcSynapse* a, const ArcSynapse* b);

#ifdef __cplusplus
}
#endif

#endif /* YARC_BRIDGE_H */
"#
}
