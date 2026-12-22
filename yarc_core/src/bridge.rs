//! `yarc-bridge` v1.0.0 — Fail-Closed Hardened Zero-Dependency AI ↔ AI Демон за ЯАRc / YARc.
//! - Thread-safe `Mutex<ArcBus<1024>>` (нулев SPSC data race).
//! - Ключов `SipHash-2-4` MAC + per-sender RFC 6479 `AntiReplayGuard` (обновяван стриктно СЛЕД MAC проверка).
//! - Ограничен брой едновременни връзки (`MAX_CONCURRENT_CONNS = 64`), лимит на HTTP тялото и LLM отговора.
//! - 100% Zero-PII: без хардкоднати потребителски пътища или частни IP адреси в сорс кода!

use crate::glyph::YarcOp;
use crate::synapse::{
    AntiReplayGuard, ArcBus, ArcSynapse, AI_NODE_ALPHA, AI_EFIRION_DSP, AI_NODE_BETA,
    AI_LOCAL_QWEN, AI_TPES_EDGE_NPU, AI_WORKER_APERTUS, DEFAULT_SESSION_KEY_HI,
    DEFAULT_SESSION_KEY_LO,
};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const DEFAULT_HTTP_ADDR: &str = "127.0.0.1:7777";
pub const DEFAULT_BIN_ADDR: &str = "127.0.0.1:7778";
pub const DEFAULT_LM_STUDIO_ADDR: &str = "127.0.0.1:1234";
const MAX_HTTP_REQ_BYTES: usize = 16 * 1024;
const MAX_LLM_RESP_BYTES: u64 = 512 * 1024;
const MAX_CONCURRENT_CONNS: usize = 64;

#[derive(Debug, Clone)]
pub struct BridgeConfig {
    pub http_addr: String,
    pub bin_addr: String,
    pub lm_studio_addr: String,
    pub peer_ai_addr: Option<String>,
    pub token_path: Option<String>,
    pub session_key_lo: u64,
    pub session_key_hi: u64,
}

impl Default for BridgeConfig {
    fn default() -> Self {
        Self {
            http_addr: DEFAULT_HTTP_ADDR.to_string(),
            bin_addr: DEFAULT_BIN_ADDR.to_string(),
            lm_studio_addr: env::var("YARC_LM_ADDR").unwrap_or_else(|_| DEFAULT_LM_STUDIO_ADDR.to_string()),
            peer_ai_addr: env::var("YARC_PEER_AI_ADDR").ok().filter(|s| !s.trim().is_empty()),
            token_path: env::var("YARC_LM_TOKEN_FILE").ok().filter(|s| !s.trim().is_empty()),
            session_key_lo: DEFAULT_SESSION_KEY_LO,
            session_key_hi: DEFAULT_SESSION_KEY_HI,
        }
    }
}

pub struct BridgeState {
    pub config: BridgeConfig,
    pub bus: Mutex<ArcBus<1024>>,
    pub replay_guards: Mutex<BTreeMap<u32, AntiReplayGuard>>,
    pub active_conns: AtomicUsize,
    pub verified_total: AtomicU64,
    pub rejected_total: AtomicU64,
    pub replay_blocked_total: AtomicU64,
    pub llm_live_calls: AtomicU64,
    pub total_verify_ns: AtomicU64,
    pub recent_traces: Mutex<Vec<String>>,
}

impl BridgeState {
    pub fn new(config: BridgeConfig) -> Self {
        Self {
            config,
            bus: Mutex::new(ArcBus::<1024>::new()),
            replay_guards: Mutex::new(BTreeMap::new()),
            active_conns: AtomicUsize::new(0),
            verified_total: AtomicU64::new(0),
            rejected_total: AtomicU64::new(0),
            replay_blocked_total: AtomicU64::new(0),
            llm_live_calls: AtomicU64::new(0),
            total_verify_ns: AtomicU64::new(0),
            recent_traces: Mutex::new(Vec::new()),
        }
    }

    pub fn load_bearer_token(&self) -> Option<String> {
        if let Ok(env_tok) = env::var("YARC_LM_TOKEN") {
            let trimmed = env_tok.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        if let Some(path) = &self.config.token_path {
            return fs::read_to_string(path)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        None
    }

    pub fn record_trace(&self, trace: String) {
        if let Ok(mut guard) = self.recent_traces.lock() {
            guard.push(trace);
            if guard.len() > 20 {
                let drop_n = guard.len() - 20;
                guard.drain(0..drop_n);
            }
        }
    }

    /// Thread-safe обработка на 128-байтов `ArcSynapse`: Ключов SipHash-2-4 MAC + Anti-Replay + ArcBus.
    pub fn process_binary_synapse(&self, frame: ArcSynapse) -> Result<(ArcSynapse, u64), &'static str> {
        let t0 = Instant::now();

        // 1. Стриктна ключова криптографска + NaN/Inf проверка ПРЕДИ докосване на Anti-Replay!
        if !frame.verify_keyed(self.config.session_key_lo, self.config.session_key_hi) {
            self.rejected_total.fetch_add(1, Ordering::Relaxed);
            self.record_trace(format!(
                "REJECTED_MAC | 0x{:08X}->0x{:08X}",
                frame.sender_ai_id, frame.receiver_ai_id
            ));
            return Err("FAIL-CLOSED [SipHash-2-4 MAC]: Невалиден подпис, ключ или NaN/Inf поле!");
        }

        // 2. Per-sender RFC 6479 Anti-Replay проверка (защита от повторно препращане)
        {
            let mut guards = self.replay_guards.lock().map_err(|_| "Replay mutex poisoned")?;
            let entry = guards.entry(frame.sender_ai_id).or_insert_with(AntiReplayGuard::new);
            if !entry.check_and_accept(frame.timestamp_ns) {
                self.rejected_total.fetch_add(1, Ordering::Relaxed);
                self.replay_blocked_total.fetch_add(1, Ordering::Relaxed);
                self.record_trace(format!(
                    "REJECTED_REPLAY | 0x{:08X} | seq={}",
                    frame.sender_ai_id, frame.timestamp_ns
                ));
                return Err("FAIL-CLOSED [RFC 6479 Anti-Replay]: Дублиран или остарял 128B AI↔AI кадър!");
            }
        }

        // 3. Thread-safe прокарване през `ArcBus<1024>`
        let valid = {
            let bus = self.bus.lock().map_err(|_| "ArcBus mutex poisoned")?;
            if !bus.try_push(frame) {
                return Err("ArcBus пълен (backpressure)");
            }
            bus.try_pop().ok_or("ArcBus празен")?
        };

        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        self.verified_total.fetch_add(1, Ordering::Relaxed);
        self.total_verify_ns.fetch_add(elapsed_ns, Ordering::Relaxed);

        let ack = ArcSynapse::new_signed_keyed(
            YarcOp::Dobro,
            valid.receiver_ai_id,
            valid.sender_ai_id,
            now_ns(),
            valid.tvrdo_mask,
            valid.confidence,
            valid.semantic_vec,
            [valid.registers[0], valid.registers[1], 432.0, elapsed_ns as f64],
            self.config.session_key_lo,
            self.config.session_key_hi,
        );
        self.record_trace(format!(
            "OK | 0x{:08X}->0x{:08X} | op=0x{:02X} | {}ns | reg0={:.2}",
            valid.sender_ai_id, valid.receiver_ai_id, valid.op_code, elapsed_ns, valid.registers[0]
        ));
        Ok((ack, elapsed_ns))
    }
}

pub fn now_ns() -> u64 {
    static LAST_NS: AtomicU64 = AtomicU64::new(1);
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    // Гарантира строга монотонност дори при два последователни кадъра в същата наносекунда
    let mut prev = LAST_NS.load(Ordering::Relaxed);
    loop {
        let next = if wall > prev { wall } else { prev.saturating_add(1) };
        match LAST_NS.compare_exchange_weak(prev, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return next,
            Err(cur) => prev = cur,
        }
    }
}

pub fn ai_name(id: u32) -> &'static str {
    match id {
        AI_NODE_ALPHA => "Node_Alpha",
        AI_NODE_BETA => "Node_Beta (Peer AI)",
        AI_LOCAL_QWEN => "LM Studio (qwen3.8-27b)",
        AI_WORKER_APERTUS => "Edge Worker (apertus-8b)",
        AI_TPES_EDGE_NPU => "TPe'S Edge NPU (SPW-01)",
        AI_EFIRION_DSP => "EfirioN Engine DSP",
        _ => "Custom YARc AI Node",
    }
}

pub fn synapse_to_bytes(frame: &ArcSynapse) -> [u8; 128] {
    unsafe { std::mem::transmute_copy(frame) }
}

pub fn synapse_from_bytes(bytes: &[u8; 128]) -> ArcSynapse {
    unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ArcSynapse) }
}

pub fn probe_tcp_online(addr: &str) -> bool {
    let Ok(sock): Result<SocketAddr, _> = addr.parse() else { return false };
    TcpStream::connect_timeout(&sock, Duration::from_millis(350)).is_ok()
}

pub fn query_openai_compatible_llm(
    addr: &str,
    model: &str,
    prompt: &str,
    bearer: Option<&str>,
) -> Result<String, String> {
    let sock: SocketAddr = addr.parse().map_err(|_| format!("Невалиден адрес '{}'", addr))?;
    let mut stream = TcpStream::connect_timeout(&sock, Duration::from_millis(900))
        .map_err(|e| format!("Възелът е в режим standby ({})", e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));

    let body = format!(
        "{{\"model\":\"{}\",\"messages\":[{{\"role\":\"system\",\"content\":\"You are a YARc ArcSynapse AI node. Reply concisely in 1-2 sentences in Bulgarian.\"}},{{\"role\":\"user\",\"content\":\"{}\"}}],\"max_tokens\":96,\"temperature\":0.3}}",
        json_escape(model),
        json_escape(prompt)
    );
    let auth_hdr = match bearer {
        Some(tok) => format!("Authorization: Bearer {}\r\n", tok),
        None => String::new(),
    };
    let req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        addr, auth_hdr, body.len(), body
    );
    stream.write_all(req.as_bytes()).map_err(|e| format!("Грешка при изпращане: {}", e))?;

    // Ограничено четене до MAX_LLM_RESP_BYTES (512 KB) — защита срещу OOM DoS!
    let mut resp = Vec::new();
    let _ = stream.take(MAX_LLM_RESP_BYTES).read_to_end(&mut resp);
    let text = String::from_utf8_lossy(&resp);
    let json_body = text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or(&text);

    extract_json_string(json_body, "content")
        .ok_or_else(|| format!("LLM отговори без content поле ({} B)", json_body.len()))
}

pub fn handle_binary_client(mut stream: TcpStream, state: Arc<BridgeState>) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = [0u8; 128];

    while stream.read_exact(&mut buf).is_ok() {
        let frame = synapse_from_bytes(&buf);
        match state.process_binary_synapse(frame) {
            Ok((ack, _)) => {
                if stream.write_all(&synapse_to_bytes(&ack)).is_err() {
                    break;
                }
            }
            Err(_) => {
                let _ = stream.write_all(&[0u8; 128]);
                break;
            }
        }
    }
}

pub fn handle_http_client(mut stream: TcpStream, state: Arc<BridgeState>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = vec![0u8; MAX_HTTP_REQ_BYTES];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    if n >= MAX_HTTP_REQ_BYTES {
        send_http(&mut stream, "413 Payload Too Large", "{\"ok\":false,\"error\":\"Надхвърлен лимит 16 KB\"}");
        return;
    }

    let req = String::from_utf8_lossy(&buf[..n]);
    if !req.contains("\r\n\r\n") {
        send_http(&mut stream, "400 Bad Request", "{\"ok\":false,\"error\":\"Непълен HTTP хедър\"}");
        return;
    }
    let first_line = req.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    let (method, path) = (parts.first().copied().unwrap_or("GET"), parts.get(1).copied().unwrap_or("/"));

    if method == "OPTIONS" {
        send_http(&mut stream, "204 No Content", "");
        return;
    }

    match (method, path) {
        ("GET", "/health") | ("GET", "/") => {
            let lm_up = probe_tcp_online(&state.config.lm_studio_addr);
            let peer_up = state.config.peer_ai_addr.as_deref().map(probe_tcp_online).unwrap_or(false);
            let ver = state.verified_total.load(Ordering::Relaxed);
            let rej = state.rejected_total.load(Ordering::Relaxed);
            let rep = state.replay_blocked_total.load(Ordering::Relaxed);
            let avg_ns = if ver > 0 { state.total_verify_ns.load(Ordering::Relaxed) / ver } else { 0 };
            let body = format!(
                "{{\"ok\":true,\"service\":\"yarc-bridge\",\"version\":\"1.0.0\",\"security\":\"SipHash-2-4 + RFC6479 Anti-Replay\",\"arc_frame_bytes\":64,\"arc_synapse_bytes\":128,\"verified_frames\":{},\"rejected_frames\":{},\"replay_blocked\":{},\"avg_bus_ns\":{},\"nodes\":{{\"lm_studio\":{{\"online\":{}}},\"peer_node\":{{\"online\":{}}}}}}}",
                ver, rej, rep, avg_ns, lm_up, peer_up
            );
            send_http(&mut stream, "200 OK", &body);
        }
        ("GET", "/stats") => {
            let ver = state.verified_total.load(Ordering::Relaxed);
            let rej = state.rejected_total.load(Ordering::Relaxed);
            let rep = state.replay_blocked_total.load(Ordering::Relaxed);
            let llm = state.llm_live_calls.load(Ordering::Relaxed);
            let traces = state.recent_traces.lock().map(|g| {
                g.iter().map(|t| format!("\"{}\"", json_escape(t))).collect::<Vec<_>>().join(",")
            }).unwrap_or_default();
            let body = format!(
                "{{\"ok\":true,\"verified_frames\":{},\"rejected_frames\":{},\"replay_blocked\":{},\"llm_live_calls\":{},\"traces\":[{}]}}",
                ver, rej, rep, llm, traces
            );
            send_http(&mut stream, "200 OK", &body);
        }
        ("POST", "/synapse") => {
            let req_body = req.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
            let sender = extract_json_u32(req_body, "sender_ai").unwrap_or(AI_NODE_ALPHA);
            let receiver = extract_json_u32(req_body, "receiver_ai").unwrap_or(AI_LOCAL_QWEN);
            let reg0 = extract_json_f64(req_body, "reg0").unwrap_or(72.0);
            if !reg0.is_finite() {
                send_http(&mut stream, "400 Bad Request", "{\"ok\":false,\"fail_closed\":true,\"error\":\"Невалидна некрайна стойност reg0 (NaN/Inf)\"}");
                return;
            }
            let tvrdo = extract_json_u64(req_body, "tvrdo_mask").unwrap_or(0xFF);
            let prompt = extract_json_string(req_body, "prompt")
                .unwrap_or_else(|| format!("Синхронизация ЯАRc сигнал reg0={:.2}", reg0));
            let tamper = req_body.contains("\"tamper\":true");

            let mut frame = ArcSynapse::new_signed_keyed(
                YarcOp::Synapse,
                sender,
                receiver,
                now_ns(),
                tvrdo,
                0.992,
                [0.95, 0.88, 0.72, 0.64, 0.51, 0.44, 0.33, 0.21],
                [reg0, 432.0, 1.0, 0.0],
                state.config.session_key_lo,
                state.config.session_key_hi,
            );
            if tamper {
                frame.registers[3] = -9999.0; // проверява че MAC-ът покрива и reg[3]!
            }

            match state.process_binary_synapse(frame) {
                Ok((ack, bus_ns)) => {
                    let (target_mode, ai_reply) = route_to_live_ai(&state, receiver, &prompt, reg0);
                    let resp_json = format!(
                        "{{\"ok\":true,\"frame_bytes\":128,\"bus_verify_ns\":{},\"sender\":\"{}\",\"receiver\":\"{}\",\"gematria_sig\":\"0x{:016X}\",\"tvrdo_mask\":\"0x{:X}\",\"harmonic_hz\":{},\"target_mode\":\"{}\",\"ai_reply\":\"{}\"}}",
                        bus_ns, ai_name(sender), ai_name(receiver), ack.gematria_sig, ack.tvrdo_mask,
                        ack.harmonic_hz, target_mode, json_escape(&ai_reply)
                    );
                    send_http(&mut stream, "200 OK", &resp_json);
                }
                Err(err) => {
                    let resp_json = format!("{{\"ok\":false,\"fail_closed\":true,\"error\":\"{}\"}}", json_escape(err));
                    send_http(&mut stream, "403 Forbidden", &resp_json);
                }
            }
        }
        _ => send_http(&mut stream, "404 Not Found", "{\"ok\":false,\"error\":\"Неизвестен път\"}"),
    }
}

fn route_to_live_ai(state: &BridgeState, receiver: u32, prompt: &str, reg0: f64) -> (&'static str, String) {
    let bearer = state.load_bearer_token();
    let target: Option<(&str, &str)> = match receiver {
        AI_LOCAL_QWEN => Some((state.config.lm_studio_addr.as_str(), "qwen/qwen3.8-27b")),
        AI_WORKER_APERTUS => Some((state.config.lm_studio_addr.as_str(), "apertus-8b-instruct-2509")),
        AI_NODE_BETA => state.config.peer_ai_addr.as_deref().map(|a| (a, "deepseek")),
        _ => None,
    };

    if let Some((addr, model)) = target {
        if probe_tcp_online(addr) {
            match query_openai_compatible_llm(addr, model, prompt, bearer.as_deref()) {
                Ok(reply) => {
                    state.llm_live_calls.fetch_add(1, Ordering::Relaxed);
                    return ("LIVE_LLM_SYNAPSE", reply);
                }
                Err(e) => return ("LLM_REACHABLE_FALLBACK", format!("{} върна: {}", ai_name(receiver), e)),
            }
        }
        return (
            "EDGE_STANDBY_SYNAPSE",
            format!("128B ArcSynapse (SipHash-2-4 + Anti-Replay) верифициран в ArcBus ({} е в standby).", ai_name(receiver)),
        );
    }

    (
        "LOCAL_EDGE_SYNAPSE_ACK",
        format!("128B ArcSynapse доставен до {} (reg0={:.2}, Ⱅ=OK, 432 Hz).", ai_name(receiver), reg0),
    )
}

fn send_http(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, body.len(), body
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn spawn_bounded<F: FnOnce() + Send + 'static>(state: &Arc<BridgeState>, f: F) {
    if state.active_conns.fetch_add(1, Ordering::SeqCst) >= MAX_CONCURRENT_CONNS {
        state.active_conns.fetch_sub(1, Ordering::SeqCst);
        return;
    }
    let st = Arc::clone(state);
    thread::spawn(move || {
        f();
        st.active_conns.fetch_sub(1, Ordering::SeqCst);
    });
}

pub fn run_daemon(config: BridgeConfig) -> Result<(), String> {
    let state = Arc::new(BridgeState::new(config.clone()));
    let bin_listener = TcpListener::bind(&config.bin_addr)
        .map_err(|e| format!("Грешка при bind на Binary порт {}: {}", config.bin_addr, e))?;
    let http_listener = TcpListener::bind(&config.http_addr)
        .map_err(|e| format!("Грешка при bind на HTTP порт {}: {}", config.http_addr, e))?;

    println!("=========================================================================");
    println!("  Ⱏ⚡ yarc-bridge v1.0.0 (Fail-Closed Hardened · SipHash-2-4 · RFC6479)");
    println!("=========================================================================");
    println!("  • Binary 128B Synapse TCP : {}", config.bin_addr);
    println!("  • Touch Studio HTTP/CORS  : http://{}", config.http_addr);
    println!("  • LM Studio Route         : [{}]", if probe_tcp_online(&config.lm_studio_addr) { "ONLINE" } else { "STANDBY" });
    println!("  • Peer AI Route           : [{}]", if config.peer_ai_addr.as_deref().map(probe_tcp_online).unwrap_or(false) { "ONLINE" } else { "STANDBY" });
    println!("  • Auth Token Loaded       : {}", if state.load_bearer_token().is_some() { "ДА (ЗАЩИТЕН)" } else { "НЕ" });
    println!("=========================================================================");

    let bin_state = Arc::clone(&state);
    thread::spawn(move || {
        for stream in bin_listener.incoming().flatten() {
            let st = Arc::clone(&bin_state);
            spawn_bounded(&bin_state, move || handle_binary_client(stream, st));
        }
    });

    for stream in http_listener.incoming().flatten() {
        let st = Arc::clone(&state);
        spawn_bounded(&state, move || handle_http_client(stream, st));
    }
    Ok(())
}

/// Пълен v1.0 Selftest: 1000 валидни 128B TCP кадри + 1 подправен MAC (reg3) + 1 Replay Attack + HTTP /health & /synapse!
pub fn run_selftest() -> Result<(), String> {
    let bin_listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let http_listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let bin_addr = bin_listener.local_addr().unwrap();
    let http_addr = http_listener.local_addr().unwrap();

    let mut cfg = BridgeConfig::default();
    cfg.bin_addr = bin_addr.to_string();
    cfg.http_addr = http_addr.to_string();
    let state = Arc::new(BridgeState::new(cfg));

    // 3 TCP връзки: 1000 валидни, 1 подправен MAC, 1 Replay Attack!
    let st_bin = Arc::clone(&state);
    let bin_srv = thread::spawn(move || {
        for _ in 0..3 {
            if let Ok((s, _)) = bin_listener.accept() {
                handle_binary_client(s, Arc::clone(&st_bin));
            }
        }
    });

    let st_http = Arc::clone(&state);
    let http_srv = thread::spawn(move || {
        for _ in 0..2 {
            if let Ok((s, _)) = http_listener.accept() {
                handle_http_client(s, Arc::clone(&st_http));
            }
        }
    });

    // 1. 1000 валидни 128B SipHash-2-4 TCP кадри
    let mut client = TcpStream::connect(bin_addr).map_err(|e| e.to_string())?;
    let _ = client.set_nodelay(true);
    let t0 = Instant::now();
    let mut captured_valid = ArcSynapse::default();
    for i in 1..=1000u64 {
        let pkt = ArcSynapse::new_signed(
            YarcOp::Synapse,
            AI_NODE_ALPHA,
            AI_NODE_BETA,
            i,
            0xFF,
            0.99,
            [0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2],
            [72.0 + (i as f64) * 0.01, 432.0, 1.0, 0.0],
        );
        if i == 500 { captured_valid = pkt; }
        client.write_all(&synapse_to_bytes(&pkt)).map_err(|e| e.to_string())?;
        let mut ack_buf = [0u8; 128];
        client.read_exact(&mut ack_buf).map_err(|e| e.to_string())?;
        let ack = synapse_from_bytes(&ack_buf);
        if !ack.verify_fast() {
            return Err("Невалиден 128B SipHash-2-4 ACK!".into());
        }
    }
    drop(client);
    let dt_tcp = t0.elapsed();

    // 2. Подправено поле semantic_vec[7] (проверява пълно 120B покритие!) -> Fail-Closed!
    let mut bad_mac = TcpStream::connect(bin_addr).map_err(|e| e.to_string())?;
    let mut spoof = ArcSynapse::new_signed(YarcOp::Synapse, AI_TPES_EDGE_NPU, AI_NODE_ALPHA, 2000, 0xFF, 0.95, [0.1; 8], [10.0; 4]);
    spoof.semantic_vec[7] = 0.999; // подмяна на последния елемент!
    bad_mac.write_all(&synapse_to_bytes(&spoof)).map_err(|e| e.to_string())?;
    let mut rej = [0u8; 128];
    bad_mac.read_exact(&mut rej).map_err(|e| e.to_string())?;
    if synapse_from_bytes(&rej).magic != 0 {
        return Err("Очакван Fail-Closed при подмяна на semantic_vec[7]!".into());
    }
    drop(bad_mac);

    // 3. Replay Attack (преизпращане на валидно подписания пакет #500!) -> Блокиран от RFC 6479 Anti-Replay!
    let mut replay_client = TcpStream::connect(bin_addr).map_err(|e| e.to_string())?;
    replay_client.write_all(&synapse_to_bytes(&captured_valid)).map_err(|e| e.to_string())?;
    let mut rep_rej = [0u8; 128];
    replay_client.read_exact(&mut rep_rej).map_err(|e| e.to_string())?;
    if synapse_from_bytes(&rep_rej).magic != 0 {
        return Err("Очакван Fail-Closed при Replay Attack!".into());
    }
    drop(replay_client);

    // 4. HTTP /health + POST /synapse
    let mut hc1 = TcpStream::connect(http_addr).map_err(|e| e.to_string())?;
    hc1.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").map_err(|e| e.to_string())?;
    let mut r1 = String::new();
    let _ = hc1.read_to_string(&mut r1);
    if !r1.contains("SipHash-2-4") { return Err(format!("Неочакван /health: {}", r1)); }

    let mut hc2 = TcpStream::connect(http_addr).map_err(|e| e.to_string())?;
    let payload = r#"{"sender_ai":2776530945,"receiver_ai":281673731,"reg0":77.6,"tvrdo_mask":255,"prompt":"v1.0 Test"}"#;
    let req2 = format!("POST /synapse HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", payload.len(), payload);
    hc2.write_all(req2.as_bytes()).map_err(|e| e.to_string())?;
    let mut r2 = String::new();
    let _ = hc2.read_to_string(&mut r2);
    if !r2.contains("\"ok\":true") { return Err(format!("Неочакван /synapse: {}", r2)); }

    let _ = bin_srv.join();
    let _ = http_srv.join();

    println!("=== ✔ yarc-bridge v1.0.0 (Fail-Closed Hardened) SELFTEST: 100% PASSED ===");
    println!(
        "  • 1000× 128 B SipHash-2-4 TCP RTT     : {:.2} ms ({:.2} µs/RTT)",
        dt_tcp.as_secs_f64() * 1000.0,
        dt_tcp.as_micros() as f64 / 1000.0
    );
    println!("  • Tamper semantic_vec[7] Test         : ✔ BLOCKED (SipHash-2-4 MAC)");
    println!("  • Replay Attack (#500) Test           : ✔ BLOCKED (RFC 6479 Anti-Replay)");
    println!("  • HTTP/CORS /health & POST /synapse   : ✔ 200 OK");
    println!(
        "  • Bridge Telemetry                    : {} валидни | {} отхвърлени ({} replay)",
        state.verified_total.load(Ordering::Relaxed),
        state.rejected_total.load(Ordering::Relaxed),
        state.replay_blocked_total.load(Ordering::Relaxed)
    );
    Ok(())
}

pub fn json_escape(s: &str) -> String {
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

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let idx = json.find(&pat)?;
    let rest = &json[idx + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') { return None; }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '"' { return Some(out); }
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(x) => out.push(x),
                None => break,
            }
        } else { out.push(c); }
    }
    None
}

fn extract_json_num_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let idx = json.find(&pat)?;
    let rest = &json[idx + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(after.len());
    let slice = &after[..end];
    if slice.is_empty() || slice.len() > 32 { None } else { Some(slice) }
}

fn extract_json_u32(json: &str, key: &str) -> Option<u32> { extract_json_num_str(json, key)?.parse().ok() }
fn extract_json_u64(json: &str, key: &str) -> Option<u64> { extract_json_num_str(json, key)?.parse().ok() }
fn extract_json_f64(json: &str, key: &str) -> Option<f64> { extract_json_num_str(json, key)?.parse().ok() }
