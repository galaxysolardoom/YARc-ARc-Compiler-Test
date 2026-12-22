//! ЯАRc / YARc Embedded Firmware Core (`yarc_embedded` v1.0.0)
//! 100% `#![no_std]`, zero-heap, zero-allocator Rust firmware module for `TPe'S`
//! (Zephyr RTOS v3.7 / ARM Cortex-M / ESP32-S3 / nRF52840 / SPW-01 Накитник / TeKi-Futorist Boots).
//!
//! DYNKV Studio · Helsinki, Finland · https://dynkv.com · contact@dynkv.com

#![cfg_attr(not(test), no_std)]

/// Магическо число `'Y','A','R','C'` (`0x43524159` little-endian).
pub const YARC_MAGIC: u32 = 0x4352_4159;
/// Версия на протокола `1.0`.
pub const YARC_VERSION_1_0: u16 = 0x0100;

// Битови флагове за ArcFrame / ArcSynapse (1:1 с yarc_core)
pub const FLAG_AI_TO_AI: u8 = 0b0000_0001;
pub const FLAG_TVRDO_PROVEN: u8 = 0b0000_0010;
pub const FLAG_ZERO_COPY: u8 = 0b0000_0100;
pub const FLAG_HARMONIC_SYNC: u8 = 0b0000_1000;
pub const FLAG_WCSSTP_VERIFIED: u8 = 0b0001_0000;

// Канонични AI & Системни възли на DYNKV Studio / TPe'S
pub const AI_NODE_ALPHA: u32 = 0xA57E_0001;
pub const AI_NODE_BETA: u32 = 0x1C47_0002;
pub const AI_LOCAL_QWEN: u32 = 0x10CA_0003;
pub const AI_WORKER_APERTUS: u32 = 0x7001_0004;
pub const AI_TPES_EDGE_NPU: u32 = 0x79E5_0005;
pub const AI_EFIRION_DSP: u32 = 0xEF10_0006;

/// 16-те онтологични оператора на ЯАRc / YARc (1-байтови бинарни опкодове).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum YarcOp {
    Az = 0x01,      // Ⰰ / ядро / az
    Buki = 0x02,    // Ⰱ / тип / buki
    Vede = 0x03,    // Ⰲ / веди / vede
    Glagoli = 0x04, // Ⰳ / глаголи / glagoli
    Dobro = 0x05,   // Ⰴ / добро / dobro
    Est = 0x06,     // Ⰵ / ест / est
    Zhivete = 0x07, // Ⰶ / живете / zhivete
    Zemlya = 0x08,  // Ⰸ / земля / zemlya
    Izhe = 0x09,    // Ⰹ / иже / izhe
    Mislite = 0x0F, // Ⰿ / мислите / mislite
    Pokoi = 0x12,   // Ⱂ / покой / pokoi
    Slovo = 0x14,   // Ⱄ / слово / slovo
    Tvrdo = 0x15,   // Ⱅ / твърдо / tvrdo
    Uk = 0x16,      // Ⱆ / ук / uk
    Frto = 0x17,    // Ⱇ / фърт / frto
    Synapse = 0x1F, // Ⱏ / синтез / synapse
}

impl YarcOp {
    #[inline(always)]
    pub const fn from_opcode(code: u8) -> Option<Self> {
        match code {
            0x01 => Some(Self::Az),
            0x02 => Some(Self::Buki),
            0x03 => Some(Self::Vede),
            0x04 => Some(Self::Glagoli),
            0x05 => Some(Self::Dobro),
            0x06 => Some(Self::Est),
            0x07 => Some(Self::Zhivete),
            0x08 => Some(Self::Zemlya),
            0x09 => Some(Self::Izhe),
            0x0F => Some(Self::Mislite),
            0x12 => Some(Self::Pokoi),
            0x14 => Some(Self::Slovo),
            0x15 => Some(Self::Tvrdo),
            0x16 => Some(Self::Uk),
            0x17 => Some(Self::Frto),
            0x1F => Some(Self::Synapse),
            _ => None,
        }
    }

    /// Глаголическа числена стойност (гематрия) — 1:1 с `yarc_core/src/glyph.rs`.
    #[inline(always)]
    pub const fn gematria(self) -> u32 {
        match self {
            Self::Az => 1,
            Self::Buki => 2,
            Self::Vede => 3,
            Self::Glagoli => 4,
            Self::Dobro => 5,
            Self::Est => 6,
            Self::Zhivete => 7,
            Self::Zemlya => 9,
            Self::Izhe => 10,
            Self::Mislite => 60,
            Self::Pokoi => 90,
            Self::Slovo => 200,
            Self::Tvrdo => 300,
            Self::Uk => 400,
            Self::Frto => 500,
            Self::Synapse => 777,
        }
    }
}

#[inline(always)]
const fn gematria_for_opcode(op_code: u8) -> u64 {
    match YarcOp::from_opcode(op_code) {
        Some(op) => op.gematria() as u64,
        None => 777,
    }
}

/// Универсален 64-байтов Zero-Copy системен кадър (`ArcFrame`).
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
pub struct ArcFrame {
    pub magic: u32,          // [0..4]
    pub version: u16,        // [4..6]
    pub op_code: u8,         // [6..7]
    pub flags: u8,           // [7..8]
    pub src_node: u32,       // [8..12]
    pub dst_node: u32,       // [12..16]
    pub timestamp_ns: u64,   // [16..24]
    pub gematria_sig: u64,   // [24..32]
    pub registers: [f64; 4], // [32..64]
}

/// Ултра-бърз 128-байтов AI ↔ AI Семантичен Синапс (`ArcSynapse`),
/// 1:1 бинарно съвместим по полета с `yarc_core/src/synapse.rs`.
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
pub struct ArcSynapse {
    // --- Кеш-линия 0 (64 байта): Заглавие, Маршрутизация и `Ⱅ` Сертификат ---
    pub magic: u32,             // [0..4]
    pub version: u16,           // [4..6]
    pub op_code: u8,            // [6..7]
    pub flags: u8,              // [7..8]
    pub sender_ai_id: u32,      // [8..12]
    pub receiver_ai_id: u32,    // [12..16]
    pub timestamp_ns: u64,      // [16..24]
    pub gematria_sig: u64,      // [24..32]
    pub tvrdo_mask: u64,        // [32..40]
    pub confidence: f32,        // [40..44]
    pub harmonic_hz: f32,       // [44..48]
    pub correlation_id: u64,    // [48..56]
    pub payload_ref: u64,       // [56..64]
    // --- Кеш-линия 1 (64 байта): Inline 8D Семантичен Вектор + 4× f64 Регистъра ---
    pub semantic_vec: [f32; 8], // [64..96]
    pub registers: [f64; 4],    // [96..128]
}

// Compile-time гаранции за точния размер и кеш-подравняване!
const _: () = assert!(core::mem::size_of::<ArcFrame>() == 64);
const _: () = assert!(core::mem::align_of::<ArcFrame>() == 64);
const _: () = assert!(core::mem::size_of::<ArcSynapse>() == 128);
const _: () = assert!(core::mem::align_of::<ArcSynapse>() == 64);

// ============================================================================
// Ключов SipHash-2-4 + Глаголическа Гематрия MAC (128-битов сесиен ключ)
// ============================================================================

#[derive(Clone, Copy)]
struct SipHasher24 {
    v0: u64,
    v1: u64,
    v2: u64,
    v3: u64,
}

impl SipHasher24 {
    #[inline(always)]
    const fn new(k0: u64, k1: u64) -> Self {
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
        self.v1 = self.v1.rotate_left(13);
        self.v1 ^= self.v0;
        self.v0 = self.v0.rotate_left(32);

        self.v2 = self.v2.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(16);
        self.v3 ^= self.v2;

        self.v0 = self.v0.wrapping_add(self.v3);
        self.v3 = self.v3.rotate_left(21);
        self.v3 ^= self.v0;

        self.v2 = self.v2.wrapping_add(self.v1);
        self.v1 = self.v1.rotate_left(17);
        self.v1 ^= self.v2;
        self.v2 = self.v2.rotate_left(32);
    }

    #[inline(always)]
    fn compress_word(&mut self, m: u64) {
        self.v3 ^= m;
        self.sipround();
        self.sipround();
        self.v0 ^= m;
    }

    #[inline(always)]
    fn finish(mut self, total_bytes_mod_256: u8) -> u64 {
        let last = (total_bytes_mod_256 as u64) << 56;
        self.compress_word(last);
        self.v2 ^= 0xff;
        self.sipround();
        self.sipround();
        self.sipround();
        self.sipround();
        self.v0 ^ self.v1 ^ self.v2 ^ self.v3
    }
}

#[inline(never)]
fn constant_time_eq_u64(a: u64, b: u64) -> bool {
    let diff = core::hint::black_box(a ^ b);
    let nz = (diff | diff.wrapping_neg()) >> 63;
    nz == 0
}

#[inline]
pub fn siphash24_bytes(key_lo: u64, key_hi: u64, data: &[u8]) -> u64 {
    let mut state = SipHasher24::new(key_lo, key_hi);
    let mut i = 0usize;
    while i + 8 <= data.len() {
        let word = (data[i] as u64)
            | ((data[i + 1] as u64) << 8)
            | ((data[i + 2] as u64) << 16)
            | ((data[i + 3] as u64) << 24)
            | ((data[i + 4] as u64) << 32)
            | ((data[i + 5] as u64) << 40)
            | ((data[i + 6] as u64) << 48)
            | ((data[i + 7] as u64) << 56);
        state.compress_word(word);
        i += 8;
    }
    let mut tail: u64 = ((data.len() & 0xff) as u64) << 56;
    let rem = data.len() - i;
    let mut j = 0usize;
    while j < rem {
        tail |= (data[i + j] as u64) << (j * 8);
        j += 1;
    }
    state.compress_word(tail);
    state.v2 ^= 0xff;
    state.sipround();
    state.sipround();
    state.sipround();
    state.sipround();
    state.v0 ^ state.v1 ^ state.v2 ^ state.v3
}

// ============================================================================
// Имплементации за ArcFrame (64 B) & ArcSynapse (128 B)
// ============================================================================

impl ArcFrame {
    pub const fn empty() -> Self {
        Self {
            magic: YARC_MAGIC,
            version: YARC_VERSION_1_0,
            op_code: YarcOp::Buki as u8,
            flags: FLAG_ZERO_COPY,
            src_node: 0,
            dst_node: 0,
            timestamp_ns: 0,
            gematria_sig: 0,
            registers: [0.0; 4],
        }
    }

    #[inline]
    pub fn compute_keyed_mac(&self, key_lo: u64, key_hi: u64) -> u64 {
        let gem = gematria_for_opcode(self.op_code);
        let mut h = SipHasher24::new(key_lo, key_hi);
        // Домейнов префикс 'FRAM' + глаголически блок U+2C00 + гематрия на опкода
        h.compress_word(0x4652_414D_2C00_0000u64 ^ gem);
        h.compress_word(
            (self.magic as u64)
                | ((self.version as u64) << 32)
                | ((self.op_code as u64) << 48)
                | ((self.flags as u64) << 56),
        );
        h.compress_word((self.src_node as u64) | ((self.dst_node as u64) << 32));
        h.compress_word(self.timestamp_ns);
        h.compress_word(self.registers[0].to_bits());
        h.compress_word(self.registers[1].to_bits());
        h.compress_word(self.registers[2].to_bits());
        h.compress_word(self.registers[3].to_bits());
        h.finish(64)
    }

    #[inline]
    pub fn sign_keyed(&mut self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        self.gematria_sig = self.compute_keyed_mac(key_lo, key_hi);
        true
    }

    #[inline]
    pub fn verify_keyed(&self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        let expected = self.compute_keyed_mac(key_lo, key_hi);
        constant_time_eq_u64(self.gematria_sig, expected)
    }
}

impl Default for ArcFrame {
    fn default() -> Self {
        Self::empty()
    }
}

impl ArcSynapse {
    pub const fn empty() -> Self {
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

    #[allow(clippy::too_many_arguments)]
    #[inline]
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
            correlation_id: timestamp_ns ^ ((sender_ai_id as u64) << 32),
            payload_ref: 0,
            semantic_vec,
            registers,
        };
        frame.gematria_sig = frame.compute_keyed_mac(key_lo, key_hi);
        frame
    }

    /// Крипто-гематричен 64-битов MAC (SipHash-2-4 + глаголическа гематрия)
    /// върху ВСИЧКИ полета на `ArcSynapse` без `gematria_sig`.
    #[inline]
    pub fn compute_keyed_mac(&self, key_lo: u64, key_hi: u64) -> u64 {
        let gem = gematria_for_opcode(self.op_code);
        let mut h = SipHasher24::new(key_lo, key_hi);
        // Домейнов префикс 'SYNA' + глаголически блок U+2C00 + гематрия
        h.compress_word(0x5359_4E41_2C00_0000u64 ^ gem);
        h.compress_word(
            (self.magic as u64)
                | ((self.version as u64) << 32)
                | ((self.op_code as u64) << 48)
                | ((self.flags as u64) << 56),
        );
        h.compress_word((self.sender_ai_id as u64) | ((self.receiver_ai_id as u64) << 32));
        h.compress_word(self.timestamp_ns);
        h.compress_word(self.tvrdo_mask);
        h.compress_word(
            (self.confidence.to_bits() as u64) | ((self.harmonic_hz.to_bits() as u64) << 32),
        );
        h.compress_word(self.correlation_id);
        h.compress_word(self.payload_ref);
        h.compress_word(
            (self.semantic_vec[0].to_bits() as u64)
                | ((self.semantic_vec[1].to_bits() as u64) << 32),
        );
        h.compress_word(
            (self.semantic_vec[2].to_bits() as u64)
                | ((self.semantic_vec[3].to_bits() as u64) << 32),
        );
        h.compress_word(
            (self.semantic_vec[4].to_bits() as u64)
                | ((self.semantic_vec[5].to_bits() as u64) << 32),
        );
        h.compress_word(
            (self.semantic_vec[6].to_bits() as u64)
                | ((self.semantic_vec[7].to_bits() as u64) << 32),
        );
        h.compress_word(self.registers[0].to_bits());
        h.compress_word(self.registers[1].to_bits());
        h.compress_word(self.registers[2].to_bits());
        h.compress_word(self.registers[3].to_bits());
        h.finish(128)
    }

    #[inline]
    pub fn sign_keyed(&mut self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        if !self.confidence.is_finite() || self.confidence < 0.0 || self.confidence > 1.0 {
            return false;
        }
        if !self.harmonic_hz.is_finite() || self.harmonic_hz < 0.0 {
            return false;
        }
        self.gematria_sig = self.compute_keyed_mac(key_lo, key_hi);
        true
    }

    /// Fail-Closed ключова верификация на `ArcSynapse`.
    #[inline]
    pub fn verify_keyed(&self, key_lo: u64, key_hi: u64) -> bool {
        if self.magic != YARC_MAGIC || self.version != YARC_VERSION_1_0 {
            return false;
        }
        if !self.confidence.is_finite() || self.confidence < 0.0 || self.confidence > 1.0 {
            return false;
        }
        if !self.harmonic_hz.is_finite() || self.harmonic_hz < 0.0 {
            return false;
        }
        let expected = self.compute_keyed_mac(key_lo, key_hi);
        constant_time_eq_u64(self.gematria_sig, expected)
    }

    /// Строга Fail-Closed верификация с изискване за активен `Ⱅ` сертификат (`tvrdo_mask != 0`).
    #[inline]
    pub fn verify_tvrdo_keyed(&self, key_lo: u64, key_hi: u64) -> bool {
        if (self.flags & FLAG_TVRDO_PROVEN) == 0 || self.tvrdo_mask == 0 {
            return false;
        }
        self.verify_keyed(key_lo, key_hi)
    }

    /// 8D косинусов семантичен резонанс изцяло в `#![no_std]` чрез `fast_sqrt_f32`.
    #[inline]
    pub fn semantic_resonance(&self, other: &Self) -> f32 {
        let mut dot = 0.0f32;
        let mut na = 0.0f32;
        let mut nb = 0.0f32;
        let mut i = 0usize;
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
        let denom = fast_sqrt_f32(na) * fast_sqrt_f32(nb);
        if !dot.is_finite() || !denom.is_finite() || denom <= 1e-12 {
            return 0.0;
        }
        let cos = dot / denom;
        cos.clamp(-1.0, 1.0)
    }
}

impl Default for ArcSynapse {
    fn default() -> Self {
        Self::empty()
    }
}

// ============================================================================
// Бърз `#![no_std]` квадратен корен (IEEE-754 оценка + 3× Newton-Raphson)
// ============================================================================

#[inline]
pub fn fast_sqrt_f32(x: f32) -> f32 {
    if !x.is_finite() || x <= 0.0 {
        return 0.0;
    }
    let (val, scale_back) = if x < f32::MIN_POSITIVE {
        (x * 281_474_976_710_656.0f32, 1.0f32 / 16_777_216.0f32)
    } else {
        (x, 1.0f32)
    };
    let mut y = f32::from_bits(0x1FBD_1DF5 + (val.to_bits() >> 1));
    y = 0.5 * (y + val / y);
    y = 0.5 * (y + val / y);
    y = 0.5 * (y + val / y);
    y * scale_back
}

// ============================================================================
// Anti-Replay монотонен 64-слотов прозорец (BLE / UWB / LoRaWAN / TPe'S)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct AntiReplayGuard {
    highest_seq: u64,
    window_mask: u64,
    initialized: u8,
    _reserved: [u8; 7],
}

const _: () = assert!(core::mem::size_of::<AntiReplayGuard>() == 24);
const _: () = assert!(core::mem::align_of::<AntiReplayGuard>() == 8);

impl AntiReplayGuard {
    pub const fn new() -> Self {
        Self {
            highest_seq: 0,
            window_mask: 0,
            initialized: 0,
            _reserved: [0; 7],
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.highest_seq = 0;
        self.window_mask = 0;
        self.initialized = 0;
        self._reserved = [0; 7];
    }

    #[inline]
    pub const fn highest_seq(&self) -> u64 {
        self.highest_seq
    }

    #[inline]
    pub const fn window_mask(&self) -> u64 {
        self.window_mask
    }

    #[inline]
    pub const fn is_initialized(&self) -> bool {
        self.initialized != 0
    }

    /// Проверява без да променя състоянието дали `seq` е свеж (не е replay или твърде стар).
    #[inline]
    pub fn would_accept(&self, seq: u64) -> bool {
        if self.initialized == 0 {
            return true;
        }
        if seq > self.highest_seq {
            return true;
        }
        let diff = self.highest_seq - seq;
        if diff >= 64 {
            return false;
        }
        (self.window_mask & (1u64 << diff)) == 0
    }

    /// Проверява и обновява 64-слотовия anti-replay прозорец (RFC 6479 стил).
    /// Да се извиква САМО след успешна крипто-верификация на MAC!
    #[inline]
    pub fn check_and_accept(&mut self, seq: u64) -> bool {
        if self.initialized == 0 {
            self.highest_seq = seq;
            self.window_mask = 1;
            self.initialized = 1;
            return true;
        }
        if seq > self.highest_seq {
            let diff = seq - self.highest_seq;
            self.window_mask = if diff >= 64 {
                1
            } else {
                (self.window_mask << diff) | 1
            };
            self.highest_seq = seq;
            return true;
        }
        let diff = self.highest_seq - seq;
        if diff >= 64 {
            return false;
        }
        let bit = 1u64 << diff;
        if (self.window_mask & bit) != 0 {
            return false;
        }
        self.window_mask |= bit;
        true
    }

    /// Атомарна Fail-Closed проверка: първо MAC подпис, после Anti-Replay прозорец по `timestamp_ns`.
    #[inline]
    pub fn verify_and_accept(&mut self, frame: &ArcSynapse, key_lo: u64, key_hi: u64) -> bool {
        if !frame.verify_keyed(key_lo, key_hi) {
            return false;
        }
        self.check_and_accept(frame.timestamp_ns)
    }
}

impl Default for AntiReplayGuard {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Статичен `#![no_std]` Zero-Alloc Ring Buffer (`EmbeddedArcRing<const N: usize>`)
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct EmbeddedArcRing<const N: usize> {
    slots: [ArcSynapse; N],
    head: usize,
    tail: usize,
    len: usize,
    dropped: u64,
}

impl<const N: usize> EmbeddedArcRing<N> {
    pub const fn new() -> Self {
        const { assert!(N > 0, "EmbeddedArcRing capacity N must be greater than 0"); }
        Self {
            slots: [ArcSynapse::empty(); N],
            head: 0,
            tail: 0,
            len: 0,
            dropped: 0,
        }
    }

    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        N
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub const fn is_full(&self) -> bool {
        self.len >= N
    }

    #[inline(always)]
    pub const fn dropped_count(&self) -> u64 {
        self.dropped
    }

    #[inline]
    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
        self.len = 0;
    }

    /// Опитва запис на `ArcSynapse` в статичния буфер (Zero-Alloc).
    /// При пълен буфер прилага backpressure: връща `false` и отчита drop без презаписване.
    #[inline]
    pub fn try_push(&mut self, frame: ArcSynapse) -> bool {
        if self.len >= N {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        if let Some(slot) = self.slots.get_mut(self.tail) {
            *slot = frame;
            self.tail = if self.tail + 1 >= N { 0 } else { self.tail + 1 };
            self.len += 1;
            true
        } else {
            false
        }
    }

    #[inline]
    pub fn try_pop(&mut self) -> Option<ArcSynapse> {
        if self.len == 0 {
            return None;
        }
        let frame = match self.slots.get(self.head) {
            Some(&f) => f,
            None => return None,
        };
        self.head = if self.head + 1 >= N { 0 } else { self.head + 1 };
        self.len -= 1;
        Some(frame)
    }

    /// Pop + Fail-Closed крипто-гематрична верификация в една операция.
    #[inline]
    pub fn try_pop_verified(
        &mut self,
        key_lo: u64,
        key_hi: u64,
    ) -> Option<Result<ArcSynapse, &'static str>> {
        self.try_pop().map(|f| {
            if f.verify_keyed(key_lo, key_hi) {
                Ok(f)
            } else {
                Err("FAIL-CLOSED [TPe'S]: Отхвърлен неподписан или компрометиран ArcSynapse кадър!")
            }
        })
    }
}

impl<const N: usize> Default for EmbeddedArcRing<N> {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// C-ABI Entrypoints за Zephyr RTOS v3.7 / C11 / Wasm32 (`yarc_tpes_*`)
// ============================================================================

#[no_mangle]
pub extern "C" fn yarc_tpes_frame_size() -> usize {
    core::mem::size_of::<ArcFrame>()
}

#[no_mangle]
pub extern "C" fn yarc_tpes_synapse_size() -> usize {
    core::mem::size_of::<ArcSynapse>()
}

/// Подписва `ArcSynapse` чрез 128-битов ключ (`key_lo`, `key_hi`).
///
/// # Safety
/// Ако `frame` е не-null, трябва да сочи към валиден, четим и записваем `ArcSynapse` (128 B).
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_sign_synapse(
    frame: *mut ArcSynapse,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let mut local = unsafe { frame.read_unaligned() };
    if !local.sign_keyed(key_lo, key_hi) {
        return false;
    }
    unsafe { frame.write_unaligned(local) };
    true
}

/// Верифицира `ArcSynapse` (Fail-Closed) чрез 128-битов ключ (`key_lo`, `key_hi`).
///
/// # Safety
/// Ако `frame` е не-null, трябва да сочи към валиден, четим `ArcSynapse` (128 B).
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_verify_synapse(
    frame: *const ArcSynapse,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let local = unsafe { frame.read_unaligned() };
    local.verify_keyed(key_lo, key_hi)
}

/// Изчислява 8D косинусов семантичен резонанс между два `ArcSynapse` кадъра.
///
/// # Safety
/// Ако `a` и `b` са не-null, трябва да сочат към валидни, четими `ArcSynapse` (128 B).
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_semantic_resonance(
    a: *const ArcSynapse,
    b: *const ArcSynapse,
) -> f32 {
    if a.is_null() || b.is_null() {
        return 0.0;
    }
    let fa = unsafe { a.read_unaligned() };
    let fb = unsafe { b.read_unaligned() };
    fa.semantic_resonance(&fb)
}

/// Инициализира `AntiReplayGuard` прозорец (24 B).
///
/// # Safety
/// Ако `guard` е не-null, трябва да сочи към записваем `AntiReplayGuard`.
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_replay_init(guard: *mut AntiReplayGuard) -> bool {
    if guard.is_null() {
        return false;
    }
    unsafe { guard.write_unaligned(AntiReplayGuard::new()) };
    true
}

/// Проверява и записва пореден `seq` в `AntiReplayGuard`.
///
/// # Safety
/// Ако `guard` е не-null, трябва да сочи към валиден, четим и записваем `AntiReplayGuard`.
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_replay_accept(guard: *mut AntiReplayGuard, seq: u64) -> bool {
    if guard.is_null() {
        return false;
    }
    let mut local = unsafe { guard.read_unaligned() };
    let ok = local.check_and_accept(seq);
    unsafe { guard.write_unaligned(local) };
    ok
}

/// Комбинирана Fail-Closed проверка: 128-битов keyed MAC + 64-слотов Anti-Replay по `timestamp_ns`.
///
/// # Safety
/// Ако `frame` и `guard` са не-null, трябва да сочат към валидни `ArcSynapse` и `AntiReplayGuard`.
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_verify_synapse_replay(
    frame: *const ArcSynapse,
    key_lo: u64,
    key_hi: u64,
    guard: *mut AntiReplayGuard,
) -> bool {
    if frame.is_null() || guard.is_null() {
        return false;
    }
    let local_frame = unsafe { frame.read_unaligned() };
    let mut local_guard = unsafe { guard.read_unaligned() };
    let ok = local_guard.verify_and_accept(&local_frame, key_lo, key_hi);
    if ok {
        unsafe { guard.write_unaligned(local_guard) };
    }
    ok
}

/// Подписва 64-байтов `ArcFrame` чрез 128-битов ключ (`key_lo`, `key_hi`).
///
/// # Safety
/// Ако `frame` е не-null, трябва да сочи към валиден `ArcFrame` (64 B).
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_sign_frame(
    frame: *mut ArcFrame,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let mut local = unsafe { frame.read_unaligned() };
    if !local.sign_keyed(key_lo, key_hi) {
        return false;
    }
    unsafe { frame.write_unaligned(local) };
    true
}

/// Верифицира 64-байтов `ArcFrame` чрез 128-битов ключ (`key_lo`, `key_hi`).
///
/// # Safety
/// Ако `frame` е не-null, трябва да сочи към валиден `ArcFrame` (64 B).
#[no_mangle]
pub unsafe extern "C" fn yarc_tpes_verify_frame(
    frame: *const ArcFrame,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let local = unsafe { frame.read_unaligned() };
    local.verify_keyed(key_lo, key_hi)
}

#[cfg(all(not(test), not(feature = "external-panic")))]
#[panic_handler]
fn yarc_tpes_panic(_info: &core::panic::PanicInfo) -> ! {
    #[cfg(target_arch = "wasm32")]
    {
        core::arch::wasm32::unreachable()
    }
    #[cfg(not(target_arch = "wasm32"))]
    loop {
        core::hint::spin_loop();
    }
}

// ============================================================================
// Инженерна тестова верификация (`cargo test`)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_KEY_LO: u64 = 0x5450_6553_4459_4E4B; // "TPeSDYNK"
    const TEST_KEY_HI: u64 = 0x562D_5350_5730_3121; // "V-SPW01!"

    #[test]
    fn test_layout_64b_128b_and_field_offsets() {
        assert_eq!(core::mem::size_of::<ArcFrame>(), 64);
        assert_eq!(core::mem::align_of::<ArcFrame>(), 64);
        assert_eq!(core::mem::size_of::<ArcSynapse>(), 128);
        assert_eq!(core::mem::align_of::<ArcSynapse>(), 64);
        assert_eq!(core::mem::size_of::<AntiReplayGuard>(), 24);
        assert_eq!(yarc_tpes_frame_size(), 64);
        assert_eq!(yarc_tpes_synapse_size(), 128);

        let syn = ArcSynapse::empty();
        let base = (&syn as *const ArcSynapse) as usize;
        assert_eq!((&syn.magic as *const u32) as usize - base, 0);
        assert_eq!((&syn.version as *const u16) as usize - base, 4);
        assert_eq!((&syn.op_code as *const u8) as usize - base, 6);
        assert_eq!((&syn.flags as *const u8) as usize - base, 7);
        assert_eq!((&syn.sender_ai_id as *const u32) as usize - base, 8);
        assert_eq!((&syn.receiver_ai_id as *const u32) as usize - base, 12);
        assert_eq!((&syn.timestamp_ns as *const u64) as usize - base, 16);
        assert_eq!((&syn.gematria_sig as *const u64) as usize - base, 24);
        assert_eq!((&syn.tvrdo_mask as *const u64) as usize - base, 32);
        assert_eq!((&syn.confidence as *const f32) as usize - base, 40);
        assert_eq!((&syn.harmonic_hz as *const f32) as usize - base, 44);
        assert_eq!((&syn.correlation_id as *const u64) as usize - base, 48);
        assert_eq!((&syn.payload_ref as *const u64) as usize - base, 56);
        assert_eq!((&syn.semantic_vec as *const [f32; 8]) as usize - base, 64);
        assert_eq!((&syn.registers as *const [f64; 4]) as usize - base, 96);
    }

    #[test]
    fn test_siphash24_rfc_reference_vector() {
        // Официален SipHash-2-4 вектор (Aumasson & Bernstein 2012):
        // key = 00 01 .. 0f, msg = 00 01 .. 0e (15 байта) => 0xa129ca6149be45e5
        let k0 = u64::from_le_bytes([0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07]);
        let k1 = u64::from_le_bytes([0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f]);
        let msg: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
        assert_eq!(siphash24_bytes(k0, k1, &msg), 0xa129_ca61_49be_45e5);
    }

    #[test]
    fn test_keyed_mac_valid_wrong_key_and_tampered_fields() {
        let mut syn = ArcSynapse::new_signed_keyed(
            YarcOp::Tvrdo,
            AI_TPES_EDGE_NPU,
            AI_NODE_ALPHA,
            1_797_300_000_000_001,
            0xCAFE_BABE_0000_0001,
            0.985,
            [0.8, 0.2, 0.1, 0.0, 0.4, 0.5, 0.6, 0.9],
            [432.0, 528.0, 1.6180339, 3.1415926],
            TEST_KEY_LO,
            TEST_KEY_HI,
        );

        assert!(syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        assert!(syn.verify_tvrdo_keyed(TEST_KEY_LO, TEST_KEY_HI));

        // Грешен ключ -> Fail-Closed
        assert!(!syn.verify_keyed(TEST_KEY_LO ^ 1, TEST_KEY_HI));
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI ^ 0x8000));
        assert!(!syn.verify_keyed(0, 0));

        // Подмяна на произволно поле -> Fail-Closed (проверка на крайни и вътрешни полета)
        let original = syn;

        syn.op_code = YarcOp::Az as u8;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        syn = original;

        syn.semantic_vec[7] += 0.0001;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        syn = original;

        syn.registers[3] -= 1e-9;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        syn = original;

        syn.confidence = 0.984;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        syn = original;

        syn.payload_ref = 42;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
        syn = original;

        syn.gematria_sig ^= 1;
        assert!(!syn.verify_keyed(TEST_KEY_LO, TEST_KEY_HI));
    }

    #[test]
    fn test_anti_replay_guard_sliding_window() {
        let mut guard = AntiReplayGuard::new();
        assert!(!guard.is_initialized());

        // Първи пакет
        assert!(guard.check_and_accept(100));
        assert!(guard.is_initialized());
        assert_eq!(guard.highest_seq(), 100);

        // Повторение (replay) на 100 -> отхвърлено
        assert!(!guard.check_and_accept(100));

        // Напредък до 105
        assert!(guard.check_and_accept(105));
        assert_eq!(guard.highest_seq(), 105);

        // Извънреден (out-of-order) в прозореца [42..105]
        assert!(guard.check_and_accept(103));
        assert!(!guard.check_and_accept(103)); // Повторно 103 -> replay!
        assert!(guard.check_and_accept(42));   // 105 - 42 = 63 < 64 (най-старият валиден слот)
        assert!(!guard.check_and_accept(42));  // Повторно 42 -> replay!
        assert!(!guard.check_and_accept(41));  // 105 - 41 = 64 >= 64 -> твърде стар!

        // Голям скок напред (diff >= 64) изчиства стария прозорец
        assert!(guard.check_and_accept(300));
        assert!(!guard.check_and_accept(236)); // 300 - 236 = 64 -> твърде стар
        assert!(guard.check_and_accept(237));  // 300 - 237 = 63 -> валиден
        assert!(!guard.check_and_accept(237)); // Replay -> отхвърлен
        assert!(!guard.check_and_accept(105)); // Отхвърля стар пакет отпреди скока

        // Тест за защита на прозореца: невалиден MAC НЕ бива да мести прозореца!
        let mut forged = ArcSynapse::new_signed_keyed(
            YarcOp::Synapse,
            AI_TPES_EDGE_NPU,
            AI_NODE_ALPHA,
            999_999,
            1,
            0.9,
            [1.0; 8],
            [0.0; 4],
            TEST_KEY_LO,
            TEST_KEY_HI,
        );
        forged.timestamp_ns = 500_000_000; // без преподписване
        assert!(!guard.verify_and_accept(&forged, TEST_KEY_LO, TEST_KEY_HI));
        assert_eq!(guard.highest_seq(), 300); // Прозорецът остава незасегнат!
    }

    #[test]
    fn test_embedded_arc_ring_push_pop_backpressure() {
        let mut ring: EmbeddedArcRing<4> = EmbeddedArcRing::new();
        assert_eq!(ring.capacity(), 4);
        assert!(ring.is_empty());
        assert!(!ring.is_full());
        assert!(ring.try_pop().is_none());

        for seq in 1u64..=4 {
            let f = ArcSynapse::new_signed_keyed(
                YarcOp::Slovo,
                AI_TPES_EDGE_NPU,
                AI_NODE_ALPHA,
                seq,
                0x11,
                1.0,
                [seq as f32; 8],
                [seq as f64; 4],
                TEST_KEY_LO,
                TEST_KEY_HI,
            );
            assert!(ring.try_push(f));
        }

        assert!(ring.is_full());
        assert_eq!(ring.len(), 4);

        // Backpressure при пълен буфер
        let overflow = ArcSynapse::empty();
        assert!(!ring.try_push(overflow));
        assert_eq!(ring.dropped_count(), 1);

        // FIFO ред и wrap-around
        let p1 = ring.try_pop_verified(TEST_KEY_LO, TEST_KEY_HI).unwrap().unwrap();
        assert_eq!(p1.timestamp_ns, 1);
        let p2 = ring.try_pop().unwrap();
        assert_eq!(p2.timestamp_ns, 2);

        // Нов запис след освобождаване (wrap-around на tail)
        let f5 = ArcSynapse::new_signed_keyed(
            YarcOp::Dobro,
            AI_TPES_EDGE_NPU,
            AI_EFIRION_DSP,
            5,
            0x22,
            0.75,
            [0.5; 8],
            [0.0; 4],
            TEST_KEY_LO,
            TEST_KEY_HI,
        );
        assert!(ring.try_push(f5));

        // Подправен кадър в буфера трябва да се отхвърли Fail-Closed при try_pop_verified
        let mut bad = ArcSynapse::empty();
        bad.gematria_sig = 0xDEAD_BEEF;
        assert!(ring.try_push(bad));

        assert_eq!(ring.try_pop_verified(TEST_KEY_LO, TEST_KEY_HI).unwrap().unwrap().timestamp_ns, 3);
        assert_eq!(ring.try_pop_verified(TEST_KEY_LO, TEST_KEY_HI).unwrap().unwrap().timestamp_ns, 4);
        assert_eq!(ring.try_pop_verified(TEST_KEY_LO, TEST_KEY_HI).unwrap().unwrap().timestamp_ns, 5);
        assert!(ring.try_pop_verified(TEST_KEY_LO, TEST_KEY_HI).unwrap().is_err());
        assert!(ring.is_empty());
    }

    #[test]
    fn test_no_std_fast_sqrt_and_8d_resonance() {
        let samples = [
            0.0f32,
            1e-40, // subnormal
            1e-30,
            1e-12,
            0.25,
            1.0,
            2.0,
            432.0,
            12345.678,
            1e15,
            1e30,
        ];
        for &x in &samples {
            let approx = fast_sqrt_f32(x);
            let exact = x.sqrt();
            if exact == 0.0 {
                assert_eq!(approx, 0.0);
            } else {
                let rel_err = (approx - exact).abs() / exact;
                assert!(
                    rel_err < 1e-6,
                    "fast_sqrt_f32({x}) = {approx}, expected {exact}, rel_err = {rel_err}"
                );
            }
        }
        assert_eq!(fast_sqrt_f32(-4.0), 0.0);
        assert_eq!(fast_sqrt_f32(f32::NAN), 0.0);

        let mut a = ArcSynapse::empty();
        let mut b = ArcSynapse::empty();
        a.semantic_vec = [1.0, 2.0, 3.0, 4.0, -1.0, -2.0, 0.5, 0.25];
        b.semantic_vec = [2.0, 4.0, 6.0, 8.0, -2.0, -4.0, 1.0, 0.5];
        assert!((a.semantic_resonance(&b) - 1.0).abs() < 1e-5);

        let mut orth = ArcSynapse::empty();
        a.semantic_vec = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        orth.semantic_vec = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert!(a.semantic_resonance(&orth).abs() < 1e-6);

        let mut opp = ArcSynapse::empty();
        opp.semantic_vec = [-5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert!((a.semantic_resonance(&opp) + 1.0).abs() < 1e-5);

        // Zero vector & NaN safety -> 0.0
        let zero = ArcSynapse::empty();
        assert_eq!(a.semantic_resonance(&zero), 0.0);
        let mut nan_v = ArcSynapse::empty();
        nan_v.semantic_vec[3] = f32::NAN;
        assert_eq!(a.semantic_resonance(&nan_v), 0.0);
    }

    #[test]
    fn test_c_abi_ffi_pointers_and_null_guards() {
        unsafe {
            assert!(!yarc_tpes_sign_synapse(core::ptr::null_mut(), TEST_KEY_LO, TEST_KEY_HI));
            assert!(!yarc_tpes_verify_synapse(core::ptr::null(), TEST_KEY_LO, TEST_KEY_HI));
            assert_eq!(yarc_tpes_semantic_resonance(core::ptr::null(), core::ptr::null()), 0.0);
            assert!(!yarc_tpes_replay_init(core::ptr::null_mut()));
            assert!(!yarc_tpes_replay_accept(core::ptr::null_mut(), 1));
            assert!(!yarc_tpes_sign_frame(core::ptr::null_mut(), TEST_KEY_LO, TEST_KEY_HI));
            assert!(!yarc_tpes_verify_frame(core::ptr::null(), TEST_KEY_LO, TEST_KEY_HI));

            let mut syn_a = ArcSynapse::empty();
            syn_a.op_code = YarcOp::Mislite as u8;
            syn_a.flags |= FLAG_TVRDO_PROVEN;
            syn_a.sender_ai_id = AI_TPES_EDGE_NPU;
            syn_a.receiver_ai_id = AI_NODE_ALPHA;
            syn_a.timestamp_ns = 77_001;
            syn_a.tvrdo_mask = 0xAA55;
            syn_a.confidence = 0.99;
            syn_a.semantic_vec = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0];

            assert!(yarc_tpes_sign_synapse(&mut syn_a, TEST_KEY_LO, TEST_KEY_HI));
            assert!(yarc_tpes_verify_synapse(&syn_a, TEST_KEY_LO, TEST_KEY_HI));
            assert!(!yarc_tpes_verify_synapse(&syn_a, TEST_KEY_LO, TEST_KEY_HI ^ 7));

            let mut syn_b = syn_a;
            syn_b.timestamp_ns = 77_002;
            assert!(yarc_tpes_sign_synapse(&mut syn_b, TEST_KEY_LO, TEST_KEY_HI));

            let res = yarc_tpes_semantic_resonance(&syn_a, &syn_b);
            assert!((res - 1.0).abs() < 1e-5);

            // Replay C-ABI защита
            let mut guard = AntiReplayGuard::new();
            assert!(yarc_tpes_replay_init(&mut guard));
            assert!(yarc_tpes_verify_synapse_replay(&syn_a, TEST_KEY_LO, TEST_KEY_HI, &mut guard));
            assert!(!yarc_tpes_verify_synapse_replay(&syn_a, TEST_KEY_LO, TEST_KEY_HI, &mut guard));
            assert!(yarc_tpes_verify_synapse_replay(&syn_b, TEST_KEY_LO, TEST_KEY_HI, &mut guard));

            // ArcFrame C-ABI защита
            let mut frame = ArcFrame::empty();
            frame.src_node = AI_EFIRION_DSP;
            frame.dst_node = AI_TPES_EDGE_NPU;
            frame.timestamp_ns = 9001;
            frame.registers = [48000.0, 16.0, 432.0, 1.0];
            assert!(yarc_tpes_sign_frame(&mut frame, TEST_KEY_LO, TEST_KEY_HI));
            assert!(yarc_tpes_verify_frame(&frame, TEST_KEY_LO, TEST_KEY_HI));
            frame.registers[2] = 440.0;
            assert!(!yarc_tpes_verify_frame(&frame, TEST_KEY_LO, TEST_KEY_HI));
        }
    }
}
