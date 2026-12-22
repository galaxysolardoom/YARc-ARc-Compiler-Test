//! ЯАRc / YARc Core (`yarc_core` v0.3.0)
//! Ултра-бърз сакрално-геометричен компилатор, Zero-Copy Универсален Мост (`ArcFrame` 64 B),
//! Двоичен AI ↔ AI Семантичен Синапс (`ArcSynapse` 128 B + Lock-Free `ArcBus`)
//! и Жив Мрежов AI ↔ AI Демон (`yarc-bridge`).

pub mod aot;
pub mod ast;
pub mod bench;
#[cfg(not(target_arch = "wasm32"))]
pub mod bridge;
pub mod domain_vectors;
pub mod gir;
pub mod glyph;
pub mod lexer;
pub mod parser;
pub mod regvm;
pub mod synapse;

use crate::ast::{Program, WireKind};
use crate::gir::GirGraph;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::regvm::CompiledBytecode;

pub fn parse_source(src: &str) -> Result<Program, String> {
    let mut lex = Lexer::new(src);
    let tokens = lex.tokenize().map_err(|e| e.to_string())?;
    let mut parser = Parser::new(tokens);
    parser.parse_program().map_err(|e| e.to_string())
}

pub fn compile_to_gir(src: &str) -> Result<Vec<GirGraph>, String> {
    let prog = parse_source(src)?;
    let mut out = Vec::with_capacity(prog.modules.len());
    for m in &prog.modules {
        out.push(GirGraph::compile_module(m)?);
    }
    Ok(out)
}

pub fn compile_to_bytecode(src: &str) -> Result<(GirGraph, CompiledBytecode), String> {
    let graphs = compile_to_gir(src)?;
    let first = graphs.into_iter().next().ok_or("Няма дефиниран ЯАRc модул")?;
    let bc = CompiledBytecode::compile(&first)?;
    Ok((first, bc))
}

pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            x => out.push(x),
        }
    }
    out
}

pub fn harmonic_hz_from_val(v: f64) -> f64 {
    const SCALE: [f64; 9] = [216.0, 243.0, 288.0, 324.0, 384.0, 432.0, 486.0, 576.0, 648.0];
    if !v.is_finite() {
        return 216.0;
    }
    SCALE[(v.abs().round() as usize) % SCALE.len()]
}

/// Експортира G-IR/2.0 граф като чист JSON (за Touch Studio v3.0 / Wasm32).
pub fn gir_to_json(gir: &GirGraph) -> String {
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str("  \"ir_version\": \"YARc-GIR/2.0\",\n");
    s.push_str(&format!("  \"module\": \"{}\",\n", escape_json_str(&gir.module_name)));
    s.push_str(&format!("  \"gematria_checksum\": {},\n", gir.gematria_checksum));
    s.push_str(&format!("  \"tvrdo_proofs_verified\": {},\n", gir.tvrdo_verified_count));
    s.push_str(&format!("  \"ai_synapses\": {},\n", gir.synapse_count));
    s.push_str("  \"arc_frame_bytes\": 64,\n");
    s.push_str("  \"arc_synapse_bytes\": 128,\n");

    s.push_str("  \"topo_order\": [");
    for (i, id) in gir.topo_order.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&format!("\"{}\"", escape_json_str(id)));
    }
    s.push_str("],\n");

    s.push_str("  \"nodes\": [\n");
    for (i, n) in gir.nodes.iter().enumerate() {
        let m = n.op.meta();
        s.push_str(&format!(
            "    {{\"id\": \"{}\", \"glyph\": \"{}\", \"op\": \"{}\", \"opcode\": \"0x{:02X}\", \"geometry\": \"{}\", \"gematria\": {}, \"has_tvrdo\": {}, \"sender_ai\": {}, \"receiver_ai\": {}}}",
            escape_json_str(&n.id),
            m.glyph,
            m.canonical,
            m.opcode,
            m.primitive.json_name(),
            m.gematria,
            n.tvrdo_proof.is_some(),
            n.sender_ai,
            n.receiver_ai
        ));
        if i + 1 < gir.nodes.len() { s.push(','); }
        s.push('\n');
    }
    s.push_str("  ],\n");

    s.push_str("  \"edges\": [\n");
    for (i, e) in gir.edges.iter().enumerate() {
        let kind_str = match e.kind {
            WireKind::Arc => "ARC_SLOVO",
            WireKind::Synapse => "AI_SYNAPSE_128B",
        };
        s.push_str(&format!(
            "    {{\"from\": \"{}\", \"to\": \"{}\", \"kind\": \"{}\"}}",
            escape_json_str(&e.from),
            escape_json_str(&e.to),
            kind_str
        ));
        if i + 1 < gir.edges.len() { s.push(','); }
        s.push('\n');
    }
    s.push_str("  ]\n}");
    s
}

/// Пълен JSON резултат от компилация + RegVM трасиране на всеки възел.
pub fn eval_to_rich_json(src: &str) -> String {
    match compile_to_bytecode(src) {
        Ok((gir, bc)) => match bc.execute_with_trace(None) {
            Ok((final_val, trace)) => {
                let mut vals_json = String::from("{");
                for (i, (k, v)) in trace.iter().enumerate() {
                    if i > 0 { vals_json.push(','); }
                    let val_str = if v.is_finite() {
                        format!("{}", (v * 10000.0).round() / 10000.0)
                    } else {
                        "\"НАРУШЕНО (false)\"".to_string()
                    };
                    vals_json.push_str(&format!("\"{}\":{}", escape_json_str(k), val_str));
                }
                vals_json.push('}');
                let hz = harmonic_hz_from_val(final_val);
                let final_str = if final_val.is_finite() {
                    format!("{}", (final_val * 10000.0).round() / 10000.0)
                } else {
                    "null".to_string()
                };
                format!(
                    "{{\"ok\":true,\"engine\":\"yarc_core.wasm v1.0.0\",\"instructions\":{},\"harmonic_hz\":{},\"final_result\":{},\"node_values\":{},\"gir\":{}}}",
                    bc.instructions.len(),
                    hz,
                    final_str,
                    vals_json,
                    gir_to_json(&gir)
                )
            }
            Err(e) => format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json_str(e)),
        },
        Err(e) => format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json_str(&e)),
    }
}

// ============================================================================
// C-ABI Native Shared Library Exports (за Python ctypes / C++ / Kotlin JNI)
// ============================================================================
#[no_mangle]
pub extern "C" fn yarc_c_sign_synapse(
    frame: *mut crate::synapse::ArcSynapse,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let mut f = unsafe { std::ptr::read_unaligned(frame) };
    if let Some(mac) = f.compute_keyed_mac(key_lo, key_hi) {
        f.gematria_sig = mac;
        unsafe { std::ptr::write_unaligned(frame, f) };
        true
    } else {
        false
    }
}

#[no_mangle]
pub extern "C" fn yarc_c_verify_synapse(
    frame: *const crate::synapse::ArcSynapse,
    key_lo: u64,
    key_hi: u64,
) -> bool {
    if frame.is_null() {
        return false;
    }
    let f = unsafe { std::ptr::read_unaligned(frame) };
    f.verify_keyed(key_lo, key_hi)
}

#[no_mangle]
pub extern "C" fn yarc_c_semantic_resonance(
    a: *const crate::synapse::ArcSynapse,
    b: *const crate::synapse::ArcSynapse,
) -> f32 {
    if a.is_null() || b.is_null() {
        return 0.0;
    }
    let fa = unsafe { std::ptr::read_unaligned(a) };
    let fb = unsafe { std::ptr::read_unaligned(b) };
    fa.semantic_resonance(&fb)
}

// ============================================================================
// WebAssembly (wasm32-unknown-unknown) Exports за TPe'S / Touch Studio v3.0
// ============================================================================
#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use super::*;
    use crate::synapse::{ArcFrame, ArcSynapse};
    use std::cell::RefCell;

    thread_local! {
        static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[no_mangle]
    pub extern "C" fn yarc_frame_size() -> usize { std::mem::size_of::<ArcFrame>() }

    #[no_mangle]
    pub extern "C" fn yarc_synapse_size() -> usize { std::mem::size_of::<ArcSynapse>() }

    #[no_mangle]
    pub extern "C" fn yarc_alloc(len: usize) -> *mut u8 {
        let mut v = Vec::<u8>::with_capacity(len);
        let p = v.as_mut_ptr();
        std::mem::forget(v);
        p
    }

    #[no_mangle]
    pub extern "C" fn yarc_dealloc(ptr: *mut u8, len: usize) {
        if !ptr.is_null() && len > 0 {
            unsafe { let _ = Vec::from_raw_parts(ptr, 0, len); }
        }
    }

    #[no_mangle]
    pub extern "C" fn yarc_eval_utf8(ptr: *const u8, len: usize) -> usize {
        let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
        let res = match std::str::from_utf8(slice) {
            Ok(src) => eval_to_rich_json(src),
            Err(_) => "{\"ok\":false,\"error\":\"Невалиден UTF-8\"}".into(),
        };
        let bytes = res.into_bytes();
        let n = bytes.len();
        OUT_BUF.with(|b| *b.borrow_mut() = bytes);
        n
    }

    #[no_mangle]
    pub extern "C" fn yarc_output_ptr() -> *const u8 {
        OUT_BUF.with(|b| b.borrow().as_ptr())
    }
}

// ============================================================================
// Автоматични Тестове (`cargo test`)
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::aot::emit_fused_native_rust;
    use crate::glyph::YarcOp;
    use crate::synapse::{
        generate_c_header, ArcBus, ArcFrame, ArcSynapse, AI_NODE_ALPHA, AI_NODE_BETA, AI_LOCAL_QWEN,
    };

    #[test]
    fn test_triscript_glagolitic_cyrillic_ascii_equivalence() {
        let glag = "Ⰰ Поток { Ⰰ a = 72; Ⰲ b(x) Ⱅ (x > 30) => x * 1.05 + 2; Ⰳ out(x); a Ⱄ➔ b; b Ⱄ➔ out; }";
        let cyr  = "ядро Поток { ядро a = 72; веди b(x) твърдо (x > 30) => x * 1.05 + 2; глаголи out(x); a --[arc]--> b; b --[arc]--> out; }";
        let asc  = "yarc Поток { az a = 72; vede b(x) tvrdo (x > 30) => x * 1.05 + 2; glagoli out(x); a --[arc]--> b; b --[arc]--> out; }";
        let diff = "yarc Other { az a = 72; vede b(x) tvrdo (x > 30) => x * 1.05 + 2; glagoli out(x); a --[arc]--> b; b --[arc]--> out; }";

        let (g1, b1) = compile_to_bytecode(glag).unwrap();
        let (g2, b2) = compile_to_bytecode(cyr).unwrap();
        let (g3, b3) = compile_to_bytecode(asc).unwrap();
        let (g4, _)  = compile_to_bytecode(diff).unwrap();

        let r1 = b1.execute_one(None).unwrap();
        let r2 = b2.execute_one(None).unwrap();
        let r3 = b3.execute_one(None).unwrap();

        assert!((r1 - 77.6).abs() < 1e-9);
        assert!((r1 - r2).abs() < 1e-9);
        assert!((r2 - r3).abs() < 1e-9);
        assert_eq!(g1.gematria_checksum, g2.gematria_checksum);
        assert_eq!(g2.gematria_checksum, g3.gematria_checksum);
        assert_ne!(g3.gematria_checksum, g4.gematria_checksum); // Криптографски структурен G-IR печат!
    }

    #[test]
    fn test_tvrdo_fail_closed_compile_and_runtime() {
        let bad = "Ⰰ SynthesisGuard { Ⰰ v = -10; Ⰲ step(x) Ⱅ (x > 0) => x * 2; v Ⱄ➔ step; }";
        let err = compile_to_gir(bad).unwrap_err();
        assert!(err.contains("TVRDO_VIOLATION"));

        let ok_src = "Ⰰ SynthesisGuard { Ⰰ v = 50; Ⰲ step(x) Ⱅ (x > 0 && x <= 100) => x * 2; v Ⱄ➔ step; }";
        let (_, bc) = compile_to_bytecode(ok_src).unwrap();
        assert_eq!(bc.execute_one(Some(50.0)).unwrap(), 100.0);
        assert!(bc.execute_one(Some(-5.0)).is_err());
    }

    #[test]
    fn test_ai_to_ai_synapse_binary_layout_verify_and_tamper_rejection() {
        assert_eq!(std::mem::size_of::<ArcFrame>(), 64);
        assert_eq!(std::mem::size_of::<ArcSynapse>(), 128);

        let bus = ArcBus::<16>::new();
        let mut pkt = ArcSynapse::new_signed(
            YarcOp::Synapse,
            AI_NODE_ALPHA,
            AI_NODE_BETA,
            123456789,
            0x0F,
            0.99,
            [1.0, 0.5, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0],
            [77.6, 432.0, 1.0, 0.0],
        );
        assert!(pkt.verify_fast());
        assert!(bus.try_push(pkt));
        let popped = bus.try_pop_verified().unwrap().unwrap();
        assert_eq!(popped.sender_ai_id, AI_NODE_ALPHA);
        assert_eq!(popped.receiver_ai_id, AI_NODE_BETA);
        assert!((popped.semantic_resonance(&pkt) - 1.0).abs() < 1e-6);

        pkt.registers[0] = 999999.0;
        assert!(!pkt.verify_fast());
        assert!(bus.try_push(pkt));
        assert!(bus.try_pop_verified().unwrap().is_err());
    }

    #[test]
    fn test_ai_synapse_syntax_aot_and_rich_json() {
        let src = r#"
            Ⰰ AI_Рояк_Мост {
                Ⱂ праг = 40;
                Ⰰ импулс = 72;
                Ⰲ нормализация(x) Ⱅ (x > 20) => x * 1.05 + 2;
                Ⱏ синапс_възел_б(x) [0xA57E0001 -> 0x1C470002] => x;
                Ⰴ консенсус(x) => x > праг;
                Ⰳ изход(x);

                импулс Ⱄ➔ нормализация;
                нормализация ==> синапс_възел_б;
                синапс_възел_б ==> консенсус;
                консенсус Ⱄ➔ изход;
            }
        "#;
        let (gir, bc) = compile_to_bytecode(src).unwrap();
        assert!(gir.synapse_count >= 2);
        assert!((bc.execute_one(None).unwrap() - 77.6).abs() < 1e-9);

        let rich = eval_to_rich_json(src);
        assert!(rich.contains("\"ok\":true"));
        assert!(rich.contains("\"YARc-GIR/2.0\""));
        assert!(rich.contains("\"AI_SYNAPSE_128B\""));

        let aot = emit_fused_native_rust(&gir).unwrap();
        assert!(aot.contains("pub extern \"C\" fn yarc_arc_execute_batch"));
        assert!(aot.contains("yarc_fused_step_verified"));

        let hdr = generate_c_header();
        assert!(hdr.contains("sizeof(ArcSynapse) == 128"));
        assert!(hdr.contains("_Alignof(ArcSynapse) == 64"));
        let _ = AI_LOCAL_QWEN;
    }

    #[test]
    fn test_fail_closed_nan_shield_wrong_key_and_replay_protection() {
        use crate::synapse::{AntiReplayGuard, ArcSynapse};
        let mut pkt = ArcSynapse::new_signed_keyed(
            YarcOp::Synapse, AI_NODE_ALPHA, AI_NODE_BETA, 42, 0xFF, 0.99,
            [0.5; 8], [10.0, 20.0, 30.0, 40.0], 0x1111, 0x2222,
        );
        assert!(pkt.verify_keyed(0x1111, 0x2222));
        assert!(!pkt.verify_keyed(0x9999, 0x2222)); // грешен ключ -> Fail-Closed!

        let mut guard = AntiReplayGuard::new();
        assert!(pkt.verify_keyed_with_replay(0x1111, 0x2222, &mut guard));
        assert!(!pkt.verify_keyed_with_replay(0x1111, 0x2222, &mut guard)); // Replay -> Fail-Closed!

        // Подмяна на registers[3] или NaN инжекция -> Fail-Closed!
        pkt.registers[3] = f64::NAN;
        assert!(!pkt.verify_keyed(0x1111, 0x2222));

        // RegVM NaN защита
        let src = "Ⰰ NaNTest { Ⰰ a = 50; Ⰲ f(x) Ⱅ (x > 0) => x * 2; a Ⱄ➔ f; }";
        let (_, bc) = compile_to_bytecode(src).unwrap();
        assert!(bc.execute_one(Some(f64::NAN)).is_err());
        assert!(bc.execute_one(Some(f64::INFINITY)).is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_yarc_bridge_tcp_and_http_selftest() {
        crate::bridge::run_selftest().expect("yarc-bridge selftest must pass 100%");
    }
}
