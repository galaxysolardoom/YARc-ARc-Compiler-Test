//! CLI Entrypoint за живия AI ↔ AI демон `yarc-bridge` v0.3.0.
//! Употреба:
//!   yarc-bridge              -> стартира HTTP (:7777) + Binary 128B TCP (:7778)
//!   yarc-bridge --selftest   -> изпълнява пълен TCP + HTTP + Fail-Closed тест

use std::env;
use std::process;
use yarc_core::bridge::{run_daemon, run_selftest, BridgeConfig};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--selftest") {
        if let Err(e) = run_selftest() {
            eprintln!("✖ SELFTEST FAILED: {}", e);
            process::exit(1);
        }
        return;
    }

    let mut cfg = BridgeConfig::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--http" => if let Some(v) = args.get(i + 1) { cfg.http_addr = v.clone(); i += 1; },
            "--bin" => if let Some(v) = args.get(i + 1) { cfg.bin_addr = v.clone(); i += 1; },
            "--lm" => if let Some(v) = args.get(i + 1) { cfg.lm_studio_addr = v.clone(); i += 1; },
            "--ich" | "--peer" => if let Some(v) = args.get(i + 1) { cfg.peer_ai_addr = Some(v.clone()); i += 1; },
            "--token" => if let Some(v) = args.get(i + 1) { cfg.token_path = Some(v.clone()); i += 1; },
            _ => {}
        }
        i += 1;
    }

    if let Err(e) = run_daemon(cfg) {
        eprintln!("✖ yarc-bridge грешка: {}", e);
        process::exit(1);
    }
}
