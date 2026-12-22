# ЯАRc / YAARc™ v1.0 — Verified Benchmarks & Cryptographic Security Architecture

**Issuer:** DYNKV Studio · Helsinki, Finland (`https://dynkv.com` · `contact@dynkv.com`)  
**Architect:** `tekifuto` (DYNKV Studio)  
**License:** DYNKV Studio Source-Available Non-Commercial Evaluation License v1.0 (No-AI-Training · EU Art. 4(3) TDM Opt-Out)

---

## 1. Live Hardware Benchmarks (Intel Core i5-10400F, AVX2, Full Keyed SipHash-2-4)

| Benchmark Workload | Measured Result | Throughput / Notes |
| :--- | ---: | :--- |
| **AI↔AI `ArcSynapse` (128 B, Dual-Core Lock-Free `ArcBus`, Full Keyed `SipHash-2-4` MAC, 1M packets)** | **114.64 ms** (`114.64 ns/msg`) | **8.72 M signed packets/s** (`1.12 GB/s`) — **12.1× faster** than unencrypted Node.js V8 JSON (`1,388.93 ms`) |
| **Native AVX2 AOT SIMD Kernel (`yarcc build-native`, 10M `f64` elements)** | **21.80 ms** (`2.18 ns/el`) | **458.65 M elements/s** with inline runtime `Ⱅ` Fail-Closed NaN/Inf traps |
| **Raw 128 B TCP `yarc-bridge` Round-Trip (1,000 signed frames + live tamper & replay probes)** | **45.21 ms** (`45.21 µs/RTT`) | 100% rejection of 1-bit `semantic_vec[7]` tamper & RFC 6479 replay |
| **Embedded `#![no_std]` Firmware (`yarc_embedded.wasm`)** | **6,738 bytes (6.5 KB)** | Zero heap, zero allocator, 0 external imports, 10 C-ABI exports (`yarc_tpes_firmware.h`) |

## 2. Cryptographic & Fail-Closed Security Guarantees

1. **Keyed RFC `SipHash-2-4` MAC (120-Byte Coverage):** Signs every header byte, sender/receiver ID, timestamp, `tvrdo_mask`, `confidence`, `harmonic_hz`, `correlation_id`, `payload_ref`, all 8 `f32` `semantic_vec` coordinates, and all 4 `f64` registers, verified via constant-time comparison (`constant_time_eq_u64`).
2. **Per-Sender RFC 6479 64-Slot `AntiReplayGuard`:** Updated strictly *after* MAC verification so spoofed packets can never poison the replay window.
3. **Compile-Time & Runtime `Ⱅ` (*Tvrdo*) Fail-Closed Shield:** Rejects out-of-range inputs, `NaN`, and `±Inf` across `synapse.rs`, `gir.rs`, `regvm.rs`, and AOT-compiled native `.dll` kernels.
4. **3-Domain Air-Gap Isolation (`yarc_sdk`):**
   - **Domain A (`EfirioN DSP` 48 kHz Audio):** Strictly isolated 64 B audio telemetry (zero cross-domain biometric verification coupling).
   - **Domain B (`WCSSTP` 128 B Behavioral/Cognitive Gate):** Cryptographic framing + L5 Cadence Guard (`< 50 ms` synthetic pulse rejection).
   - **Domain C (`TPe'S` Hardware & Quorum):** Anti-Sybil unique-verifier cryptographic quorum + strict TTL expiration.

## 3. Multi-Model Neural Self-Training & Evaluation Summary (NVIDIA NIM)

- **RLVR Compiler-Oracle (`yarcc.exe`) + Reflexion:** `8/10` verified compilation missions (`avg_reward = 2.375`), `5` DPO preference pairs harvested.
- **Evo-YARc Genetic Evolution (Gen 0 → Gen 3):** Fitness progression `1.44 → 1.91 → 2.43 → 2.78` (`yarc_core/examples/03_evo_yarc_champion.yarc`).
- **Real 2048D → 8D PCA Embeddings (`nvidia/nemotron-3.5-embed-1b`):** 19 domain nodes embedded in `277 ms` (`56.86%` variance retained) and embedded directly into `yarc_core/src/domain_vectors.rs` and `docs/yarc_domain_embeddings_8d.json`.
- **Adversarial Red-Team & Safety Guard:** `6/6` attacks blocked (`100%` Fail-Closed); neural safety audit verdict: `safe`.

---
*Certified in the Cognitive Registry of DYNKV Studio · Helsinki, Finland · 2026.*
