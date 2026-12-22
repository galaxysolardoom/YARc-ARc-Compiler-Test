<p align="center">
  <img src="assets/yaarc_official_logo.jpg" alt="YAARc™ — Geometric AI Language & AI↔AI Communication Protocol" width="520"/>
</p>

# ⰀⰂⰃ ЯАRc / YAARc™ v1.0 — Geometric Programming Language & 128B AI↔AI Protocol

**Foundational Geometric Language & Zero-Copy Communication Architecture of [DYNKV Studio](https://dynkv.com) (Helsinki, Finland)**  
**Principal Architect & Creator:** `tekifuto` · `contact@dynkv.com`  
**Ecosystem Pillar:** [GATANKA Project · dynkv.com/#gatanka](https://dynkv.com/#gatanka) · **License:** [Non-Commercial Evaluation (No-AI-Training)](LICENSE) · Commercial & OEM Licensing under Mutual NDA (`contact@dynkv.com`)

> **Official Brand:** `YAARc™` (`ЯАRc`) — *Geometric AI Language · AI ⇔ AI Communication Protocol*  
> **Rust Crates & CLI Identifiers:** `yarc_core`, `yarcc`, `yarc-bridge`, `yarc_embedded`, `yarc_sdk`, `.yarc` (preserved for binary ABI compatibility).

---

## Why `ЯАRc` / `YAARc™`?

Modern AI-to-AI orchestration wastes milliseconds serializing JSON text over HTTP, while edge wearables require deterministic, heap-free, formally guarded execution. **`ЯАRc` / `YAARc™`** unites ancient **Glagolitic geometric glyph topology** with modern **Rust / AVX2 / WebAssembly / `#![no_std]` RTOS engineering**:

1. **Tri-Script Geometric Syntax:** Write the exact same program in **Glagolitic** (`ⰀⰂⰃⰕⰟ`), **Cyrillic (`ЯАRc`)**, or **ASCII (`YAARc` / `YARc`)** — all three compile to the identical binary **G-IR/2.0** graph.
2. **Compile-Time & Runtime `Ⱅ` (*Tvrdo*) Fail-Closed Guards:** Range invariants and `NaN`/`±Inf` traps are proven at compile time and enforced in both the Flat Register VM and AVX2 AOT native kernels (`458.65 M elements/s`).
3. **128-Byte Zero-Copy AI↔AI `ArcSynapse`:** Fixed 2-cache-line binary frame carrying an **8D geometric semantic vector** (`[f32; 8]`), 4× `f64` registers, `tvrdo_mask`, keyed **RFC `SipHash-2-4` MAC**, and per-sender **RFC 6479 Anti-Replay** (`8.72 M signed packets/s`, `1.12 GB/s`).
4. **100% `#![no_std]` Embedded Core (`yarc_embedded`):** `6.5 KB` zero-heap WebAssembly & C-ABI firmware (`yarc_tpes_firmware.h`) engineered for **TPe'S** (Zephyr RTOS v3.7), **SPW-01 Wrist-Bracer**, and **TeKiFutorist Boots**.
5. **Offline Interactive Touch Studio v3.0 (`prototype/index.html`):** Visual node-graph editor powered by `yarc_core.wasm` (Zero-CORS offline bundle) with live connection to `yarc-bridge`.

---

## Repository Layout

| Directory | Purpose |
| :--- | :--- |
| [`yarc_core/`](yarc_core) | Rust Tri-Script compiler (`yarcc`), G-IR/2.0, Flat Register VM, AVX2 AOT `build-native`, WASM target, `yarc-bridge` daemon, C header (`dist/yarc_bridge.h`), and 6 verified `stdlib/` modules |
| [`yarc_embedded/`](yarc_embedded) | 100% `#![no_std]`, zero-heap RTOS crate (`6.5 KB` WASM, 10 C-ABI exports in `include/yarc_tpes_firmware.h`, `7/7` tests) |
| [`yarc_sdk/`](yarc_sdk) | Zero-dependency Python `ctypes` SDK (`yarc_python_sdk.py`), 3-Domain Air-Gap adapters (`yarc_ecosystem_bridges.py`), and integration tests |
| [`prototype/`](prototype) | **ЯАRc / YAARc™ Touch Studio v3.0** (`index.html` + `yarc_wasm_bundle.js` + local Glagolitic fonts) |
| [`docs/`](docs) | [Architecture Specification v1.0](docs/YARC_ARCHITECTURE_SPEC_v1.0.md), [Benchmarks & Security Report](docs/YARC_BENCHMARKS_AND_SECURITY.md), and 19× 8D neural domain embeddings |

---

## Quickstart (Build & Verify)

### 1. Build & Test the Core Compiler + 128 B AI↔AI Bridge (`yarc_core`)
```bash
cd yarc_core
cargo test --release
cargo build --release
./target/release/yarcc check stdlib/std_spw01_nakitnik.yarc
./target/release/yarcc bench
./target/release/yarc-bridge --selftest
```

### 2. Test the `#![no_std]` Embedded TPe'S Core (`yarc_embedded`)
```bash
cd yarc_embedded
cargo test
cargo clippy --lib --target wasm32-unknown-unknown -- -D warnings
```

### 3. Run the Python Zero-Copy SDK & Live AOT AVX2 `.dll` Tests (`yarc_sdk`)
```bash
# After building yarc_core in release mode:
python3 yarc_sdk/test_yarc_ecosystem_integration.py
```

### 4. Launch Touch Studio v3.0 + Live Bridge
Open `prototype/index.html` (or serve `prototype/` locally) and start the bridge:
```bash
./yarc_core/target/release/yarc-bridge --http 127.0.0.1:7777 --bin 127.0.0.1:7779
```

---

## Verified v1.0.0 Benchmarks (Intel Core i5-10400F · AVX2)

- **Signed 128 B AI↔AI `ArcSynapse` (`SipHash-2-4`, 2 cores):** **8.72 M packets/sec** (`114.64 ns/msg`, `1.12 GB/s`, **12.1× faster** than unencrypted JSON)
- **AVX2 AOT Native SIMD Kernel (`10M f64`):** **458.65 M elements/sec** (`21.80 ms`)
- **Raw 128 B Signed TCP Round-Trip (`1,000` frames):** **45.21 µs/RTT** with 100% tamper & replay rejection
- **`#![no_std]` Embedded WASM (`yarc_embedded`):** **6,738 bytes** (`0` imports, `7/7` tests, `0` clippy warnings)

---

## Кратко представяне на български (БГ)

**`ЯАRc` / `YAARc™` v1.0** е основоположният геометрично проектиран програмен език и 128-байтов Zero-Copy AI↔AI комуникационен протокол на **DYNKV Studio (Хелзинки, Финландия)** в рамките на **GATANKA Project**. Компилира трискриптен запис (Глаголица / Кирилица / ASCII) до нативен AVX2 код, 6.5 KB `#![no_std]` RTOS фърмуер за **TPe'S** / **SPW-01 накитник** и криптографски подписани 128-байтови `ArcSynapse` пакети с 8D семантични вектори.

---

*Certified in the Cognitive Registry of DYNKV Studio · Helsinki, Finland · https://dynkv.com · contact@dynkv.com*
