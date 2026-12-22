#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Интегриран TDD & Security Тестов Пакет за ЯАRc / YARc v1.0 Екосистемни Мостове.
Тества:
  1. Нативен Rust `yarc_core.dll` (ctypes): 64B ArcFrame, 128B ArcSynapse, SipHash-2-4 MAC, Tamper & NaN Fail-Closed.
  2. Реални NVIDIA NIM 8D семантични вектори за 19 доменни възела (косинусов резонанс в Rust).
  3. Домейн A (EfirioN Engine DSP) строга изолация (strictly isolated audio-only contour, zero security/biometric coupling).
  4. Домейн B (WCSSTP 128B) Air-Gap, L5 Cadence Guard (<50ms блок) и битова граница [0..7]==0.
  5. Домейн C (TPe'S SPW-01 + Distributed Edge Core Quorum Consensus): защита от дублирани гласове, подправени подписи и изтекъл TTL.
  6. Реална AOT компилация `yarcc.exe build-native` -> зареждане на компилиран AVX2 `.dll` и изпълнение от Python!
"""

import subprocess
import tempfile
import time
import unittest
from pathlib import Path

from yarc_ecosystem_bridges import (
    EfirionAudioArcAdapter,
    KEY_DOMAIN_C_CORE,
    QuorumConsensusYarcBridge,
    TpesHardwareYarcBridge,
    WcsstpYarcAdapter,
)
from yarc_python_sdk import (
    AI_NODE_ALPHA,
    AI_NODE_BETA,
    OP_DOBRO,
    OP_SYNAPSE,
    PROJECT_DIR,
    YarcNativeBridge,
    run_aot_dll_batch,
)


class TestYarcV1EcosystemIntegration(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.bridge = YarcNativeBridge()

    def test_01_native_dll_siphash_sign_verify_and_tamper_block(self):
        pkt = self.bridge.make_signed_synapse(
            OP_SYNAPSE, AI_NODE_ALPHA, AI_NODE_BETA, 0xFF, (72.0, 77.6, 432.0, 1.0)
        )
        self.assertTrue(self.bridge.verify(pkt))
        # Грешен ключ -> Fail-Closed
        self.assertFalse(self.bridge.verify(pkt, key_lo=0x1234, key_hi=0x5678))
        # Подмяна на registers[3] -> Fail-Closed
        pkt.registers[3] = -999.0
        self.assertFalse(self.bridge.verify(pkt))

    def test_02_nvidia_nim_8d_domain_vectors_loaded_and_resonant(self):
        self.assertGreaterEqual(len(self.bridge.domain_vectors), 17)
        tpes = TpesHardwareYarcBridge(self.bridge)
        f_spw = tpes.emit_subsystem_telemetry("01_HARDWARE_PERIFERIS", (72.0, 52.0, 4000.0, 120.0))
        f_self = tpes.emit_subsystem_telemetry("01_HARDWARE_PERIFERIS", (74.0, 52.0, 4000.0, 120.0))
        f_lib = tpes.emit_subsystem_telemetry("14_ARCHIVE_INDEXING", (512.0, 1.0, 0.0, 0.0))
        self.assertTrue(self.bridge.verify(f_spw, *KEY_DOMAIN_C_CORE))
        self.assertAlmostEqual(self.bridge.resonance(f_spw, f_self), 1.0, places=4)
        self.assertLess(self.bridge.resonance(f_spw, f_lib), 0.99)

    def test_03_domain_a_efirion_dsp_airgap_and_demarcation(self):
        frame = EfirionAudioArcAdapter.pack_audio_telemetry(72.0, 48000.0, -14.2, 0.0)
        self.assertEqual(frame.registers[1], 48000.0)
        dsp_yarc = (PROJECT_DIR / "yarc_core" / "stdlib" / "std_efirion_dsp.yarc").read_text(encoding="utf-8").lower()
        self.assertIn("strictly isolated audio-only contour", dsp_yarc)
        self.assertNotIn("wcsstp", dsp_yarc)
        self.assertNotIn("internal_flagship", dsp_yarc)

    def test_04_domain_b_wcsstp_128b_airgap_and_cadence_guard(self):
        wcsstp = WcsstpYarcAdapter(self.bridge)
        ok_frame = wcsstp.encode_wcsstp_verdict(
            agent_hash_id=0x55AA1234, v_score=87.5, cadence_delta_s=1.4,
            ttl_s=300.0, agent_class=1, p_human=0.96,
            somatic_7_plus_risk=[0.9, 0.85, 0.8, 0.7, 0.6, 0.75, 0.88, 0.05],
        )
        ok, msg = wcsstp.verify_wcsstp_frame(ok_frame)
        self.assertTrue(ok, msg)

        # Бот с 10ms темпорален пулс -> Fail-Closed на L5!
        bot_frame = wcsstp.encode_wcsstp_verdict(
            agent_hash_id=0x55AA9999, v_score=85.0, cadence_delta_s=0.01,
            ttl_s=300.0, agent_class=1, p_human=0.9,
            somatic_7_plus_risk=[0.1] * 8,
        )
        ok_bot, msg_bot = wcsstp.verify_wcsstp_frame(bot_frame)
        self.assertFalse(ok_bot)
        self.assertIn("Cadence Guard", msg_bot)

    def test_05_domain_c_quorum_consensus_hardened(self):
        verifiers = {0xA000 + i: (0x1000 + i, 0x2000 + i) for i in range(1, 8)}  # 7 верификатора -> кворум 5
        quorum = QuorumConsensusYarcBridge(self.bridge, verifiers)
        future_ns = time.time_ns() + 60_000_000_000

        # Опит за превземане чрез 6 повторни гласа от ЕДИН верификатор -> БЛОКИРАНО!
        v1 = self.bridge.make_signed_synapse(OP_DOBRO, 0xA001, AI_NODE_ALPHA, 0xFF, (1, 0, 0, 1.0), key_lo=0x1001, key_hi=0x2001)
        res_sybil = quorum.evaluate_synapse_votes("PROP-SYBIL", [v1] * 6, future_ns)
        self.assertFalse(res_sybil.approved)
        self.assertEqual(res_sybil.unique_valid_votes, 1)

        # 5 уникални, криптографски подписани гласа -> ОДОБРЕНО!
        valid_votes = [
            self.bridge.make_signed_synapse(OP_DOBRO, 0xA000 + i, AI_NODE_ALPHA, 0xFF, (1, 0, 0, 1.0), key_lo=0x1000 + i, key_hi=0x2000 + i)
            for i in range(1, 6)
        ]
        res_ok = quorum.evaluate_synapse_votes("PROP-VALID", valid_votes, future_ns)
        self.assertTrue(res_ok.approved, res_ok.reason)
        self.assertEqual(res_ok.unique_valid_votes, 5)

        # Изтекъл TTL -> Fail-Closed!
        res_exp = quorum.evaluate_synapse_votes("PROP-EXPIRED", valid_votes, expires_at_ns=100)
        self.assertFalse(res_exp.approved)

    def test_06_live_aot_build_native_dll_and_execute_from_python(self):
        yarcc = (PROJECT_DIR / "yarc_core" / "target" / "release" / "yarcc.exe") if (PROJECT_DIR / "yarc_core" / "target" / "release" / "yarcc.exe").exists() else (PROJECT_DIR / "yarc_core" / "dist" / "yarcc.exe")
        src_yarc = PROJECT_DIR / "yarc_core" / "examples" / "01_ai_swarm_bridge.yarc"
        with tempfile.TemporaryDirectory() as td:
            out_dll = Path(td) / "spw01_aot_kernel.dll"
            proc = subprocess.run(
                [str(yarcc), "build-native", str(src_yarc), str(out_dll)],
                capture_output=True, text=True, encoding="utf-8", timeout=30,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr or proc.stdout)
            self.assertTrue(out_dll.exists())
            # Изпълняваме реално компилирания от .yarc AVX2 DLL директно от Python!
            # 72.0 -> (72*1.05+2)=77.6 -> (77.6*0.98+0.5)=76.548; -15.0 -> Ⱅ Fail-Closed -> NaN!
            import math
            outs = run_aot_dll_batch(out_dll, [72.0, 100.0, -15.0])
            self.assertAlmostEqual(outs[0], 76.548, places=4)
            self.assertAlmostEqual(outs[1], (100.0 * 1.05 + 2.0) * 0.98 + 0.5, places=4)
            self.assertTrue(math.isnan(outs[2]))  # -15.0 блокирано от runtime Ⱅ Тврьдо!


if __name__ == "__main__":
    unittest.main(verbosity=2)
