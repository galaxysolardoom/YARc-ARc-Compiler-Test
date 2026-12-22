#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
ЯАRc / YARc v1.0 Zero-Copy Python SDK (`yarc_python_sdk.py`)
DYNKV Studio · Хелзинки · 10 Декември 2026
Свързва Python подсистемите на екосистемата директно към нативния Rust `yarc_core.dll`
(64B ArcFrame, 128B AI↔AI ArcSynapse с SipHash-2-4 MAC, 8D NVIDIA NIM вектори и 128B TCP сокет).
Zero External Dependencies (само стандартна библиотека + ctypes).
"""

import ctypes
import json
import socket
import struct
import time
from pathlib import Path
from typing import Dict, List, Optional, Tuple

SDK_DIR = Path(__file__).resolve().parent
PROJECT_DIR = SDK_DIR.parent
DEFAULT_DLL_PATH = (PROJECT_DIR / "yarc_core" / "target" / "release" / "yarc_core.dll") if (PROJECT_DIR / "yarc_core" / "target" / "release" / "yarc_core.dll").exists() else (PROJECT_DIR / "yarc_core" / "dist" / "yarc_core.dll")
EMBEDDINGS_JSON_PATH = PROJECT_DIR / "docs" / "yarc_domain_embeddings_8d.json"

YARC_MAGIC = 0x43524159
YARC_VERSION_1_0 = 0x0100

FLAG_AI_TO_AI = 0x01
FLAG_TVRDO_PROVEN = 0x02
FLAG_ZERO_COPY = 0x04
FLAG_HARMONIC_SYNC = 0x08
FLAG_WCSSTP_VERIFIED = 0x10

OP_AZ = 0x01
OP_BUKI = 0x02
OP_VEDE = 0x03
OP_GLAGOLI = 0x04
OP_DOBRO = 0x05
OP_MISLITE = 0x0F
OP_SLOVO = 0x14
OP_TVRDO = 0x15
OP_SYNAPSE = 0x1F

AI_NODE_ALPHA = 0xA57E0001
AI_NODE_BETA = 0x1C470002
AI_LOCAL_QWEN = 0x10CA0003
AI_WORKER_APERTUS = 0x70010004
AI_TPES_EDGE_NPU = 0x79E50005
AI_EFIRION_DSP = 0xEF100006

DEFAULT_KEY_LO = 0xD1D017E8A57E2C00
DEFAULT_KEY_HI = 0x9E3779B97F4A7C15


class ArcFrame(ctypes.Structure):
    """64-байтов Zero-Copy системен кадър (1 CPU кеш-линия, 1:1 с Rust/C-ABI)."""
    _fields_ = [
        ("magic", ctypes.c_uint32),
        ("version", ctypes.c_uint16),
        ("op_code", ctypes.c_uint8),
        ("flags", ctypes.c_uint8),
        ("src_node", ctypes.c_uint32),
        ("dst_node", ctypes.c_uint32),
        ("timestamp_ns", ctypes.c_uint64),
        ("gematria_sig", ctypes.c_uint64),
        ("registers", ctypes.c_double * 4),
    ]


class ArcSynapse(ctypes.Structure):
    """128-байтов AI↔AI Семантичен Синапс (1:1 с Rust `ArcSynapse` и WCSSTP 128 B)."""
    _fields_ = [
        ("magic", ctypes.c_uint32),
        ("version", ctypes.c_uint16),
        ("op_code", ctypes.c_uint8),
        ("flags", ctypes.c_uint8),
        ("sender_ai_id", ctypes.c_uint32),
        ("receiver_ai_id", ctypes.c_uint32),
        ("timestamp_ns", ctypes.c_uint64),
        ("gematria_sig", ctypes.c_uint64),
        ("tvrdo_mask", ctypes.c_uint64),
        ("confidence", ctypes.c_float),
        ("harmonic_hz", ctypes.c_float),
        ("correlation_id", ctypes.c_uint64),
        ("payload_ref", ctypes.c_uint64),
        ("semantic_vec", ctypes.c_float * 8),
        ("registers", ctypes.c_double * 4),
    ]


assert ctypes.sizeof(ArcFrame) == 64, f"ArcFrame must be 64B, got {ctypes.sizeof(ArcFrame)}"
assert ctypes.sizeof(ArcSynapse) == 128, f"ArcSynapse must be 128B, got {ctypes.sizeof(ArcSynapse)}"


class YarcNativeBridge:
    """Нативен ctypes интерфейс към компилирания Rust `yarc_core.dll`."""

    def __init__(self, dll_path: Path = DEFAULT_DLL_PATH):
        if not dll_path.exists():
            raise FileNotFoundError(f"Липсва нативен yarc_core.dll: {dll_path}")
        self.lib = ctypes.CDLL(str(dll_path))

        self.lib.yarc_c_sign_synapse.argtypes = [ctypes.POINTER(ArcSynapse), ctypes.c_uint64, ctypes.c_uint64]
        self.lib.yarc_c_sign_synapse.restype = ctypes.c_bool

        self.lib.yarc_c_verify_synapse.argtypes = [ctypes.POINTER(ArcSynapse), ctypes.c_uint64, ctypes.c_uint64]
        self.lib.yarc_c_verify_synapse.restype = ctypes.c_bool

        self.lib.yarc_c_semantic_resonance.argtypes = [ctypes.POINTER(ArcSynapse), ctypes.POINTER(ArcSynapse)]
        self.lib.yarc_c_semantic_resonance.restype = ctypes.c_float

        self.domain_vectors: Dict[str, List[float]] = {}
        if EMBEDDINGS_JSON_PATH.exists():
            data = json.loads(EMBEDDINGS_JSON_PATH.read_text(encoding="utf-8"))
            for prof in data.get("profiles", []):
                self.domain_vectors[prof["service"]] = prof["semantic_vec_8d"]

    def make_signed_synapse(
        self,
        op_code: int,
        sender_ai: int,
        receiver_ai: int,
        tvrdo_mask: int,
        registers: Tuple[float, float, float, float],
        semantic_vec: Optional[List[float]] = None,
        confidence: float = 0.99,
        harmonic_hz: float = 432.0,
        flags: int = FLAG_AI_TO_AI | FLAG_TVRDO_PROVEN | FLAG_ZERO_COPY | FLAG_HARMONIC_SYNC,
        key_lo: int = DEFAULT_KEY_LO,
        key_hi: int = DEFAULT_KEY_HI,
        seq_ns: Optional[int] = None,
    ) -> ArcSynapse:
        ts = seq_ns if seq_ns is not None else time.time_ns()
        vec = semantic_vec if (semantic_vec and len(semantic_vec) == 8) else [0.5, 0.5, 0.25, 0.25, 0.1, 0.1, 0.1, 0.1]
        frame = ArcSynapse(
            magic=YARC_MAGIC,
            version=YARC_VERSION_1_0,
            op_code=op_code,
            flags=flags,
            sender_ai_id=sender_ai,
            receiver_ai_id=receiver_ai,
            timestamp_ns=ts,
            gematria_sig=0,
            tvrdo_mask=tvrdo_mask,
            confidence=confidence,
            harmonic_hz=harmonic_hz,
            correlation_id=((ts * 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF) ^ (sender_ai << 32) ^ receiver_ai,
            payload_ref=0,
            semantic_vec=(ctypes.c_float * 8)(*vec),
            registers=(ctypes.c_double * 4)(*registers),
        )
        ok = self.lib.yarc_c_sign_synapse(ctypes.byref(frame), key_lo, key_hi)
        if not ok:
            raise ValueError("Грешка при SipHash-2-4 подписване на ArcSynapse!")
        return frame

    def verify(self, frame: ArcSynapse, key_lo: int = DEFAULT_KEY_LO, key_hi: int = DEFAULT_KEY_HI) -> bool:
        return bool(self.lib.yarc_c_verify_synapse(ctypes.byref(frame), key_lo, key_hi))

    def resonance(self, a: ArcSynapse, b: ArcSynapse) -> float:
        return float(self.lib.yarc_c_semantic_resonance(ctypes.byref(a), ctypes.byref(b)))

    def send_over_tcp_bridge(self, frame: ArcSynapse, host: str = "127.0.0.1", port: int = 7778, timeout: float = 2.0) -> Optional[ArcSynapse]:
        """Изпраща сурови 128 байта по TCP към `yarc-bridge` и получава подписан 128 B ACK."""
        raw_out = bytes(frame)
        assert len(raw_out) == 128
        with socket.create_connection((host, port), timeout=timeout) as sock:
            sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            sock.sendall(raw_out)
            raw_in = b""
            while len(raw_in) < 128:
                chunk = sock.recv(128 - len(raw_in))
                if not chunk:
                    return None
                raw_in += chunk
        ack = ArcSynapse.from_buffer_copy(raw_in)
        return ack if ack.magic == YARC_MAGIC else None


def run_aot_dll_batch(aot_dll_path: Path, values: List[float]) -> List[float]:
    """Зарежда AOT-компилиран от `yarcc build-native` AVX2 `.dll`, изпълнява Zero-Copy пакет и освобождава дръжката."""
    lib = ctypes.CDLL(str(aot_dll_path))
    try:
        lib.yarc_arc_execute_batch.argtypes = [ctypes.POINTER(ctypes.c_double), ctypes.POINTER(ctypes.c_double), ctypes.c_size_t]
        lib.yarc_arc_execute_batch.restype = ctypes.c_size_t
        n = len(values)
        in_arr = (ctypes.c_double * n)(*values)
        out_arr = (ctypes.c_double * n)()
        done = lib.yarc_arc_execute_batch(in_arr, out_arr, n)
        if done != n:
            raise RuntimeError(f"AOT batch failure: expected {n}, got {done}")
        return [out_arr[i] for i in range(n)]
    finally:
        if hasattr(ctypes, "windll"):
            kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
            kernel32.FreeLibrary.argtypes = [ctypes.c_void_p]
            kernel32.FreeLibrary.restype = ctypes.c_int
            kernel32.FreeLibrary(lib._handle)
