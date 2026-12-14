//! Авто-генерирани от NVIDIA NIM (`nvidia/nemotron-3.5-embed-1b`, 2048D -> PCA 8D)
//! Семантични координати за 128-байтовия `ArcSynapse` протокол на Върховното Командване и 17-те Служби.

pub struct ServiceSemanticProfile {
    pub code: &'static str,
    pub node_id: u32,
    pub semantic_vec: [f32; 8],
}

pub const CREW_SEMANTIC_PROFILES: [ServiceSemanticProfile; 19] = [
    ServiceSemanticProfile { code: "00_CORE_ALPHA", node_id: 0xA57E0001, semantic_vec: [0.661461f32, 0.035945f32, 0.239473f32, 0.198996f32, -0.482496f32, 0.304573f32, -0.267304f32, -0.259254f32] },
    ServiceSemanticProfile { code: "00_PEER_BETA", node_id: 0x1C470002, semantic_vec: [0.653403f32, -0.059647f32, -0.297587f32, -0.188811f32, 0.010642f32, -0.190516f32, 0.497398f32, -0.401851f32] },
    ServiceSemanticProfile { code: "01_BOATSWAIN_PERIFERIS", node_id: 0x79E50005, semantic_vec: [0.336362f32, -0.014019f32, 0.44016f32, 0.068479f32, 0.695959f32, -0.06924f32, -0.346355f32, 0.281281f32] },
    ServiceSemanticProfile { code: "02_CHIEF_ENGINEER_ADNC", node_id: 0xA0020001, semantic_vec: [-0.168434f32, 0.463357f32, 0.330451f32, -0.301785f32, 0.128439f32, 0.308009f32, -0.297599f32, -0.597266f32] },
    ServiceSemanticProfile { code: "03_GALLEY_METABOLISM", node_id: 0xA0030001, semantic_vec: [-0.574807f32, -0.631531f32, -0.081433f32, -0.194681f32, 0.245301f32, -0.112559f32, -0.348449f32, 0.178811f32] },
    ServiceSemanticProfile { code: "04_MEDIC_ASKLEPIOS", node_id: 0xA0040001, semantic_vec: [-0.049788f32, -0.343309f32, -0.393407f32, -0.184816f32, -0.547385f32, 0.308078f32, -0.199131f32, 0.506496f32] },
    ServiceSemanticProfile { code: "05_APOTHECARY_ENZYMES", node_id: 0xA0050001, semantic_vec: [-0.551687f32, -0.781042f32, -0.231895f32, -0.066747f32, 0.149825f32, -0.041126f32, -0.043819f32, 0.036406f32] },
    ServiceSemanticProfile { code: "06_BIOLOGIST_CHIRON_INBL", node_id: 0xA0060001, semantic_vec: [-0.627304f32, -0.3931f32, 0.122881f32, -0.227136f32, 0.092313f32, 0.492313f32, 0.284416f32, -0.231269f32] },
    ServiceSemanticProfile { code: "07_CHEMIST_MNAMP_LAB", node_id: 0xA0070001, semantic_vec: [-0.566243f32, -0.152826f32, 0.39942f32, -0.629765f32, 0.015576f32, -0.314436f32, -0.026183f32, 0.008686f32] },
    ServiceSemanticProfile { code: "08_NAVIGATOR_ATLAS", node_id: 0xA0080001, semantic_vec: [0.318203f32, -0.101486f32, -0.681787f32, -0.141712f32, -0.178086f32, 0.18355f32, 0.530493f32, 0.238127f32] },
    ServiceSemanticProfile { code: "09_LOOKOUT_OPTICS", node_id: 0xA0090001, semantic_vec: [0.657779f32, -0.097074f32, 0.210668f32, -0.281073f32, 0.349158f32, -0.148999f32, 0.407525f32, 0.352607f32] },
    ServiceSemanticProfile { code: "10_COMMS_ELEKTRHA_SHERMES", node_id: 0xA0100001, semantic_vec: [-0.016184f32, 0.645739f32, -0.547923f32, -0.299403f32, 0.108664f32, -0.039873f32, -0.419707f32, 0.057842f32] },
    ServiceSemanticProfile { code: "11_MERCHANT_LOGISTICS", node_id: 0xA0110001, semantic_vec: [-0.027964f32, -0.284938f32, -0.241488f32, 0.517034f32, -0.271072f32, -0.493999f32, -0.373173f32, -0.36826f32] },
    ServiceSemanticProfile { code: "12_IMPRESARIO_SHUMO_LILY", node_id: 0xEF100006, semantic_vec: [-0.253481f32, 0.520531f32, 0.073017f32, -0.228092f32, -0.270356f32, -0.662131f32, 0.301785f32, -0.06966f32] },
    ServiceSemanticProfile { code: "13_TREASURER_PARALII", node_id: 0xA0130001, semantic_vec: [-0.381135f32, 0.222861f32, -0.048558f32, 0.785563f32, 0.156867f32, -0.234466f32, 0.215221f32, 0.244338f32] },
    ServiceSemanticProfile { code: "14_LIBRARIAN_MEMORIA", node_id: 0xA0140001, semantic_vec: [-0.332657f32, 0.081099f32, -0.016152f32, 0.313217f32, 0.261354f32, 0.516777f32, 0.441191f32, -0.504364f32] },
    ServiceSemanticProfile { code: "15_GUARD_AEGIDA_GATANKA", node_id: 0xA0150001, semantic_vec: [0.039232f32, 0.579654f32, -0.143798f32, 0.334737f32, 0.177453f32, 0.598915f32, -0.046852f32, 0.37061f32] },
    ServiceSemanticProfile { code: "16_MARINES_OPS", node_id: 0xA0160001, semantic_vec: [0.696135f32, -0.475802f32, 0.048679f32, 0.258372f32, 0.064692f32, -0.180501f32, -0.343932f32, -0.254616f32] },
    ServiceSemanticProfile { code: "17_YUNGI_SYNAPSE_SWARM", node_id: 0x70010004, semantic_vec: [-0.012358f32, 0.180856f32, 0.708639f32, 0.096223f32, -0.609864f32, 0.087549f32, 0.056063f32, 0.270125f32] },
];
