//! CLI Компилатор `yarcc` v0.2.0 за езика ЯАRc / YARc.
//! DYNKV Studio · Хелзинки · tekifuto

use std::env;
use std::fs;
use std::process;
use yarc_core::aot::emit_fused_native_rust;
use yarc_core::bench::run_full_benchmark;
use yarc_core::glyph::YarcOp;
use yarc_core::synapse::{
    generate_c_header, ArcBus, ArcSynapse, AI_NODE_ALPHA, AI_NODE_BETA, AI_LOCAL_QWEN, AI_TPES_EDGE_NPU,
};
use yarc_core::{compile_to_bytecode, compile_to_gir};

fn usage() {
    println!("=========================================================================");
    println!("  Ⰰ⚡ ЯАRc / YARc COMPILER & AI↔AI SYNAPSE ENGINE (`yarcc` v0.2.0)");
    println!("  DYNKV Studio · Zero-Copy · AVX2 Graph-Fusion · 128B AI↔AI ArcSynapse");
    println!("=========================================================================");
    println!("Команди:");
    println!("  yarcc bench                  — Жив хардуерен бенчмарк (10M SIMD + 1M AI↔AI пакета)");
    println!("  yarcc ai-demo                — Жива демонстрация на AI↔AI ArcSynapse рояк + Fail-Closed");
    println!("  yarcc check <file.yarc>      — Статична верификация Ⱅ (Тврьдо) и G-IR/2.0");
    println!("  yarcc run <file.yarc>        — Компилира до 64-bit Flat Register VM и изпълнява");
    println!("  yarcc emit-native <file>     — Генерира AOT слят AVX2 SIMD + C-ABI код");
    println!("  yarcc build-native <f> <out> — AOT компилира .yarc директно до нативен AVX2 .dll");
    println!("  yarcc emit-header [out.h]    — Генерира Zero-Copy C/Zephyr/JNI хедър yarc_bridge.h");
}

fn read_src(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Грешка при четене на '{}': {}", path, e);
        process::exit(1);
    })
}

fn run_ai_demo() {
    println!("=== Ⱏ ЯАRc / YARc: УЛТРА-БЪРЗА AI ↔ AI КОМУНИКАЦИЯ (`ArcSynapse` 128 B) ===");
    let bus = ArcBus::<64>::new();

    // 1. Node_Alpha -> Node_Beta (Peer AI): Синхронизация на курс и биометричен резонанс
    let p1 = ArcSynapse::new_signed(
        YarcOp::Synapse,
        AI_NODE_ALPHA,
        AI_NODE_BETA,
        1_000_000_001,
        0b1111_1111, // 8/8 доказани Ⱅ слоя
        0.994,
        [0.95, 0.88, 0.72, 0.64, 0.51, 0.44, 0.33, 0.21],
        [72.0, 77.6, 432.0, 0.000],
    );
    // 2. Node_Alpha -> Локален LM Studio (qwen3.8): Делегиране на евристичен Ⰿ анализ
    let p2 = ArcSynapse::new_signed(
        YarcOp::Mislite,
        AI_NODE_ALPHA,
        AI_LOCAL_QWEN,
        1_000_000_050,
        0b0000_1111,
        0.971,
        [0.92, 0.85, 0.70, 0.60, 0.50, 0.40, 0.30, 0.20],
        [48.0, 210.0, 432.0, 1.0],
    );
    // 3. SPW-01 Накитник (TPe'S Edge NPU) -> Node_Alpha: Компрометиран пакет (тест на Fail-Closed защита!)
    let mut p3_spoof = ArcSynapse::new_signed(
        YarcOp::Glagoli,
        AI_TPES_EDGE_NPU,
        AI_NODE_ALPHA,
        1_000_000_100,
        0b0000_0011,
        0.90,
        [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8],
        [100.0, 0.0, 0.0, 0.0],
    );
    p3_spoof.registers[0] = -9999.0; // подмяна на данните в полет!

    bus.try_push(p1);
    bus.try_push(p2);
    bus.try_push(p3_spoof);

    let mut idx = 1;
    while let Some(res) = bus.try_pop_verified() {
        match res {
            Ok(pkt) => {
                let res_score = pkt.semantic_resonance(&p1);
                println!(
                    "  ✔ Кадър #{} [128 B | 0x{:08X} ══► 0x{:08X}] Опкод: 0x{:02X} | Ⱅ=0x{:X} | Увереност: {:.1}% | Резонанс: {:.4} | Reg0={:.1} | {} Hz",
                    idx, pkt.sender_ai_id, pkt.receiver_ai_id, pkt.op_code, pkt.tvrdo_mask,
                    pkt.confidence * 100.0, res_score, pkt.registers[0], pkt.harmonic_hz
                );
            }
            Err(e) => {
                println!("  ✖ Кадър #{} БЛОКИРАН НА ВХОДА: {}", idx, e);
            }
        }
        idx += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
        return;
    }

    match args[1].as_str() {
        "bench" => run_full_benchmark(),
        "ai-demo" => run_ai_demo(),
        "check" => {
            let path = args.get(2).unwrap_or_else(|| { eprintln!("Липсва .yarc файл"); process::exit(1); });
            let src = read_src(path);
            match compile_to_gir(&src) {
                Ok(gs) => {
                    for g in gs {
                        println!(
                            "✔ [Ⰴ ЯАRc ВАЛИДИРАН] Модул '{}' | Възли: {} | Канали: {} | AI Синапси Ⱏ: {} | Ⱅ Доказателства: {} | Гематрия: {}",
                            g.module_name, g.nodes.len(), g.edges.len(), g.synapse_count, g.tvrdo_verified_count, g.gematria_checksum
                        );
                    }
                }
                Err(e) => { eprintln!("✖ {}", e); process::exit(1); }
            }
        }
        "run" => {
            let path = args.get(2).unwrap_or_else(|| { eprintln!("Липсва .yarc файл"); process::exit(1); });
            let src = read_src(path);
            match compile_to_bytecode(&src) {
                Ok((gir, bc)) => match bc.execute_one(None) {
                    Ok(val) => {
                        println!(
                            "▶ [ЯАRc RegVM] Модул '{}' | Инструкции: {} | Ⱅ Доказателства: {} | Гематрия: {} | Резултат: {}",
                            gir.module_name, bc.instructions.len(), gir.tvrdo_verified_count, gir.gematria_checksum, val
                        );
                    }
                    Err(e) => { eprintln!("✖ {}", e); process::exit(1); }
                },
                Err(e) => { eprintln!("✖ {}", e); process::exit(1); }
            }
        }
        "emit-native" => {
            let path = args.get(2).unwrap_or_else(|| { eprintln!("Липсва .yarc файл"); process::exit(1); });
            let src = read_src(path);
            match compile_to_gir(&src) {
                Ok(gs) => {
                    for g in gs {
                        match emit_fused_native_rust(&g) {
                            Ok(code) => println!("{}", code),
                            Err(e) => { eprintln!("✖ {}", e); process::exit(1); }
                        }
                    }
                }
                Err(e) => { eprintln!("✖ {}", e); process::exit(1); }
            }
        }
        "build-native" => {
            let path = args.get(2).unwrap_or_else(|| { eprintln!("Употреба: yarcc build-native <file.yarc> <out.dll>"); process::exit(1); });
            let out_bin = args.get(3).unwrap_or_else(|| { eprintln!("Употреба: yarcc build-native <file.yarc> <out.dll>"); process::exit(1); });
            let src = read_src(path);
            let gs = compile_to_gir(&src).unwrap_or_else(|e| { eprintln!("✖ {}", e); process::exit(1); });
            let first = gs.first().unwrap_or_else(|| { eprintln!("✖ Няма модул"); process::exit(1); });
            let rs_code = emit_fused_native_rust(first).unwrap_or_else(|e| { eprintln!("✖ {}", e); process::exit(1); });
            let tmp_rs = env::temp_dir().join(format!("yarc_aot_{}.rs", first.module_name.len()));
            fs::write(&tmp_rs, &rs_code).unwrap_or_else(|e| { eprintln!("✖ Грешка при запис: {}", e); process::exit(1); });
            let status = process::Command::new("rustc")
                .args(["--crate-type=cdylib", "-C", "opt-level=3", "-C", "target-cpu=native", "-o", out_bin])
                .arg(&tmp_rs)
                .status()
                .unwrap_or_else(|e| { eprintln!("✖ Грешка при стартиране на rustc: {}", e); process::exit(1); });
            let _ = fs::remove_file(&tmp_rs);
            if status.success() {
                println!("✔ AOT AVX2 нативен модул компилиран успешно: {}", out_bin);
            } else {
                eprintln!("✖ rustc върна код {:?}", status.code());
                process::exit(1);
            }
        }
        "emit-header" => {
            let hdr = generate_c_header();
            if let Some(out_path) = args.get(2) {
                fs::write(out_path, hdr).unwrap_or_else(|e| { eprintln!("Грешка при запис: {}", e); process::exit(1); });
                println!("✔ Генериран C/Zephyr/JNI хедър: {}", out_path);
            } else {
                println!("{}", hdr);
            }
        }
        _ => usage(),
    }
}
