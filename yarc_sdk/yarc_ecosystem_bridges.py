#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
ЯАRc / YARc v1.0 — ЕКОСИСТЕМНИ МОСТОВЕ ЗА ВСИЧКИ СЛОЕВЕ НА DYNKV STUDIO
DYNKV Studio · Хелзинки · 10 Декември 2026

Реализира 3-домейнната Air-Gap архитектура за сигурност на DYNKV Studio:
  • ДОМЕЙН A (Публичен Аудио DSP — strictly isolated audio-only contour, zero security/biometric coupling): EfirioN Engine DSP 48 kHz (64B ArcFrame)
  • ДОМЕЙН B (Zero-PII EU AI Act Чл. 50): WCSSTP 128B <-> ArcSynapse 128B (битове [8..15], нулирани [0..7])
  • ДОМЕЙН C (Хардуерно Ядро): TPe'S (SPW-01 Накитник, TeKi-Futorist Boots, периферни подсистеми) + Distributed Edge Core Quorum Consensus
"""

import hashlib
import math
import time
from dataclasses import dataclass
from typing import Dict, List, Optional, Tuple

from yarc_python_sdk import (
    AI_NODE_ALPHA,
    AI_EFIRION_DSP,
    AI_NODE_BETA,
    AI_TPES_EDGE_NPU,
    ArcFrame,
    ArcSynapse,
    FLAG_AI_TO_AI,
    FLAG_HARMONIC_SYNC,
    FLAG_TVRDO_PROVEN,
    FLAG_WCSSTP_VERIFIED,
    FLAG_ZERO_COPY,
    OP_DOBRO,
    OP_GLAGOLI,
    OP_SYNAPSE,
    YARC_MAGIC,
    YARC_VERSION_1_0,
    YarcNativeBridge,
)

# Отделни 128-битови доменни ключове (Air-Gap криптографска изолация!)
KEY_DOMAIN_B_WCSSTP = (0xB0B0_5753_5354_5001, 0xCAFE_BEEF_2C00_0002)
KEY_DOMAIN_C_CORE = (0xC0C0_ED6E_A57E_2C00, 0x9E37_79B9_7F4A_7C15)


# ==============================================================================
# ДОМЕЙН A: EfirioN Engine DSP (48 kHz Аудио — СТРОГО ИЗОЛИРАН ОТ ВЪТРЕШНИ СЛОЕВЕ)
# ==============================================================================
class EfirionAudioArcAdapter:
    """Публичен 64-байтов Zero-Copy мост за EfirioN Engine DSP (48 kHz PCM / Ambient Transparency)."""

    @staticmethod
    def pack_audio_telemetry(bpm_fitness: float, sample_rate_hz: float, rms_db: float, hazard_level: float) -> ArcFrame:
        return ArcFrame(
            magic=YARC_MAGIC,
            version=YARC_VERSION_1_0,
            op_code=OP_GLAGOLI,
            flags=FLAG_ZERO_COPY | FLAG_HARMONIC_SYNC,
            src_node=AI_EFIRION_DSP,
            dst_node=AI_EFIRION_DSP,
            timestamp_ns=time.time_ns(),
            gematria_sig=0,
            registers=(bpm_fitness, sample_rate_hz, rms_db, hazard_level),
        )


# ==============================================================================
# ДОМЕЙН B: WCSSTP (128 B) <-> ArcSynapse (128 B) Zero-PII Мост (EU AI Act Art. 50)
# ==============================================================================
class WcsstpYarcAdapter:
    """1:1 бинарен мост между WCSSTP (Zero-PII) и 128-байтов ArcSynapse с нулирани битове [0..7]."""

    def __init__(self, bridge: YarcNativeBridge):
        self.bridge = bridge

    def encode_wcsstp_verdict(
        self,
        agent_hash_id: int,
        v_score: float,
        cadence_delta_s: float,
        ttl_s: float,
        agent_class: int,
        p_human: float,
        somatic_7_plus_risk: List[float],
        wcsstp_layers_mask: int = 0x0F,
    ) -> ArcSynapse:
        # Гаранция на границата на Домейн B: битове [0..7] са СТРОГО 0x00, WCSSTP заема само [8..15]!
        safe_mask = (wcsstp_layers_mask & 0xFF) << 8
        assert (safe_mask & 0xFF) == 0, "Нарушение на Домейн B Air-Gap!"
        flags = FLAG_AI_TO_AI | FLAG_TVRDO_PROVEN | FLAG_ZERO_COPY | FLAG_WCSSTP_VERIFIED
        return self.bridge.make_signed_synapse(
            op_code=OP_DOBRO,
            sender_ai=agent_hash_id & 0xFFFFFFFF,
            receiver_ai=AI_NODE_ALPHA,
            tvrdo_mask=safe_mask,
            registers=(v_score, cadence_delta_s, ttl_s, float(agent_class)),
            semantic_vec=somatic_7_plus_risk[:8],
            confidence=max(0.0, min(1.0, p_human)),
            flags=flags,
            key_lo=KEY_DOMAIN_B_WCSSTP[0],
            key_hi=KEY_DOMAIN_B_WCSSTP[1],
        )

    def verify_wcsstp_frame(self, frame: ArcSynapse) -> Tuple[bool, str]:
        if not self.bridge.verify(frame, KEY_DOMAIN_B_WCSSTP[0], KEY_DOMAIN_B_WCSSTP[1]):
            return False, "FAIL-CLOSED: Невалиден SipHash-2-4 MAC за Домейн B (WCSSTP)"
        if (frame.flags & FLAG_WCSSTP_VERIFIED) == 0:
            return False, "FAIL-CLOSED: Липсва FLAG_WCSSTP_VERIFIED"
        if (frame.tvrdo_mask & 0xFF) != 0:
            return False, "FAIL-CLOSED: Нарушен Air-Gap — неразрешени битове [0..7] в Домейн B!"
        if frame.registers[1] < 0.05:
            return False, "FAIL-CLOSED: WCSSTP L5 Cadence Guard — машинен темпорален пулс (<50ms)!"
        return True, f"WCSSTP OK | V-Score={frame.registers[0]:.1f} | Class={int(frame.registers[3])}"


# ==============================================================================
# ДОМЕЙН C: TPe'S (Хардуерни Подсистеми) & Distributed Edge Core Quorum Consensus Мост
# ==============================================================================
class TpesHardwareYarcBridge:
    """Свързва телеметрията на TPe'S (SPW-01 Накитник, TeKi-Futorist Boots, Spatial Navigation, Comms Relay) към 128B ArcSynapse."""

    def __init__(self, bridge: YarcNativeBridge):
        self.bridge = bridge

    def emit_subsystem_telemetry(
        self,
        service_profile_code: str,
        reg_tuple: Tuple[float, float, float, float],
        receiver_ai: int = AI_NODE_ALPHA,
        tvrdo_mask: int = 0xFF,
    ) -> ArcSynapse:
        vec = self.bridge.domain_vectors.get(service_profile_code)
        return self.bridge.make_signed_synapse(
            op_code=OP_SYNAPSE,
            sender_ai=AI_TPES_EDGE_NPU,
            receiver_ai=receiver_ai,
            tvrdo_mask=tvrdo_mask,
            registers=reg_tuple,
            semantic_vec=vec,
            confidence=0.995,
            key_lo=KEY_DOMAIN_C_CORE[0],
            key_hi=KEY_DOMAIN_C_CORE[1],
        )


@dataclass
class QuorumConsensusVerdict:
    proposal_id: str
    quorum_required: int
    unique_valid_votes: int
    approved: bool
    reason: str


class QuorumConsensusYarcBridge:
    """
    Fail-Closed втвърден мост за Trusted Minority Protocol (floor/ceil(sqrt(n)) + 1) върху 128B ArcSynapse:
    - Дедупликация по уникален `sender_ai_id` (един верификатор = макс. 1 глас!)
    - Задължителна ключова SipHash-2-4 проверка за всеки 128 B глас
    - Задължителен кворум `max(5, ceil(sqrt(n)) + 1)` и TTL проверка!
    """

    MIN_VERIFIERS = 5

    def __init__(self, bridge: YarcNativeBridge, trusted_verifiers: Dict[int, Tuple[int, int]]):
        self.bridge = bridge
        self.trusted_verifiers = trusted_verifiers  # verifier_id -> (key_lo, key_hi)

    def required_quorum(self) -> int:
        n = len(self.trusted_verifiers)
        return max(self.MIN_VERIFIERS, math.isqrt(n) + 1 if math.isqrt(n) * math.isqrt(n) == n else math.isqrt(n) + 2)

    def evaluate_synapse_votes(
        self,
        proposal_id: str,
        votes: List[ArcSynapse],
        expires_at_ns: int,
        now_ns: Optional[int] = None,
    ) -> QuorumConsensusVerdict:
        cur_ns = now_ns if now_ns is not None else time.time_ns()
        req = self.required_quorum()
        if cur_ns >= expires_at_ns:
            return QuorumConsensusVerdict(proposal_id, req, 0, False, "FAIL-CLOSED: TTL на предложението е изтекъл!")

        seen_voters: Dict[int, bool] = {}
        for v in votes:
            vid = v.sender_ai_id
            if vid not in self.trusted_verifiers or vid in seen_voters:
                continue  # Непознат верификатор или опит за повторно гласуване!
            k_lo, k_hi = self.trusted_verifiers[vid]
            if not self.bridge.verify(v, k_lo, k_hi):
                continue  # Подправен глас!
            if v.op_code != OP_DOBRO:
                continue
            seen_voters[vid] = (v.registers[3] > 0.0)

        approvals = sum(1 for ok in seen_voters.values() if ok)
        total_valid = len(seen_voters)
        if total_valid < req:
            return QuorumConsensusVerdict(proposal_id, req, total_valid, False, f"Недостатъчен кворум ({total_valid}/{req})")
        ratio = approvals / total_valid
        approved = ratio >= 0.67
        return QuorumConsensusVerdict(
            proposal_id,
            req,
            total_valid,
            approved,
            f"Кворум постигнат ({approvals}/{total_valid} = {ratio*100:.1f}%)" if approved else "Отхвърлено от кворума",
        )
