//! Tri-Script Онтологична Матрица на ЯАRc / YARc:
//! 1. Сакрална Глаголица (`Ⰰ`..`Ⱇ`, U+2C00..U+2C5F)
//! 2. Кирилски ЯАRc запис (`ядро`, `веди`, `добро`, `глаголи`, `мислите`, `твърдо`, `синтез`...)
//! 3. Каноничен YARc ASCII (`az`, `vede`, `dobro`, `glagoli`, `mislite`, `tvrdo`, `synapse`...)
//! Всеки оператор се свежда до 1-байтов бинарен опкод за ултра-бърз AI↔AI обмен (`ArcSynapse`).

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SacredPrimitive {
    Circle = 1,   // ○ Състояние / Памет
    Cross = 2,    // + Действие / Хардуер / Време-Пространство
    Triangle = 3, // Δ Логика / Чиста функция / Доказателство / AI
    Stream = 4,   // ~ Канал / Zero-Copy Мост / AI Синапс
}

impl SacredPrimitive {
    pub fn symbol(self) -> &'static str {
        match self {
            SacredPrimitive::Circle => "○",
            SacredPrimitive::Cross => "+",
            SacredPrimitive::Triangle => "Δ",
            SacredPrimitive::Stream => "~",
        }
    }

    pub fn json_name(self) -> &'static str {
        match self {
            SacredPrimitive::Circle => "CIRCLE_STATE",
            SacredPrimitive::Cross => "CROSS_ACTION",
            SacredPrimitive::Triangle => "TRIANGLE_LOGIC",
            SacredPrimitive::Stream => "STREAM_ARC",
        }
    }
}

/// 16-те онтологични оператора на ЯАRc / YARc (1-байтови бинарни опкодове за ArcSynapse).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum YarcOp {
    Az = 0x01,       // Ⰰ / ядро / az — Модул / Входен източник
    Buki = 0x02,     // Ⰱ / тип / buki — Zero-Copy 64B структура
    Vede = 0x03,     // Ⰲ / веди / vede — Чиста SIMD функция
    Glagoli = 0x04,  // Ⰳ / глаголи / glagoli — Изход / Хардуер / IO
    Dobro = 0x05,    // Ⰴ / добро / dobro — Предикат / Хармония / Консенсус
    Est = 0x06,      // Ⰵ / ест / est — Патърн мачинг
    Zhivete = 0x07,  // Ⰶ / живете / zhivete — Актор / Реактивен осцилатор
    Zemlya = 0x08,   // Ⰸ / земля / zemlya — Статична Arena памет / Хардуер
    Izhe = 0x09,     // Ⰹ / иже / izhe — Zero-Copy Референция
    Mislite = 0x0F,  // Ⰿ / мислите / mislite — Невронен AI възел / LLM мост
    Pokoi = 0x12,    // Ⱂ / покой / pokoi — Неизменна константа
    Slovo = 0x14,    // Ⱄ / слово / slovo — Поточен канал
    Tvrdo = 0x15,    // Ⱅ / твърдо / tvrdo — Формално доказателство (Zero-Check Fast Path)
    Uk = 0x16,       // Ⱆ / ук / uk — Векторен цикъл
    Frto = 0x17,     // Ⱇ / фърт / frto — Интерфейсна граница / C-ABI
    Synapse = 0x1F,  // Ⱏ / синтез / synapse — Директен AI ↔ AI двоичен синапс (128 B)
}

#[derive(Debug, Clone, Copy)]
pub struct OpMeta {
    pub op: YarcOp,
    pub opcode: u8,
    pub glyph: char,
    pub cyrillic: &'static str,
    pub canonical: &'static str,
    pub gematria: u32,
    pub primitive: SacredPrimitive,
}

impl YarcOp {
    pub fn meta(self) -> OpMeta {
        match self {
            YarcOp::Az => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰰ', cyrillic: "ядро", canonical: "az", gematria: 1, primitive: SacredPrimitive::Circle },
            YarcOp::Buki => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰱ', cyrillic: "тип", canonical: "buki", gematria: 2, primitive: SacredPrimitive::Circle },
            YarcOp::Vede => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰲ', cyrillic: "веди", canonical: "vede", gematria: 3, primitive: SacredPrimitive::Triangle },
            YarcOp::Glagoli => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰳ', cyrillic: "глаголи", canonical: "glagoli", gematria: 4, primitive: SacredPrimitive::Cross },
            YarcOp::Dobro => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰴ', cyrillic: "добро", canonical: "dobro", gematria: 5, primitive: SacredPrimitive::Triangle },
            YarcOp::Est => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰵ', cyrillic: "ест", canonical: "est", gematria: 6, primitive: SacredPrimitive::Triangle },
            YarcOp::Zhivete => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰶ', cyrillic: "живете", canonical: "zhivete", gematria: 7, primitive: SacredPrimitive::Cross },
            YarcOp::Zemlya => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰸ', cyrillic: "земля", canonical: "zemlya", gematria: 9, primitive: SacredPrimitive::Circle },
            YarcOp::Izhe => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰹ', cyrillic: "иже", canonical: "izhe", gematria: 10, primitive: SacredPrimitive::Stream },
            YarcOp::Mislite => OpMeta { op: self, opcode: self as u8, glyph: 'Ⰿ', cyrillic: "мислите", canonical: "mislite", gematria: 60, primitive: SacredPrimitive::Triangle },
            YarcOp::Pokoi => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱂ', cyrillic: "покой", canonical: "pokoi", gematria: 90, primitive: SacredPrimitive::Circle },
            YarcOp::Slovo => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱄ', cyrillic: "слово", canonical: "slovo", gematria: 200, primitive: SacredPrimitive::Stream },
            YarcOp::Tvrdo => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱅ', cyrillic: "твърдо", canonical: "tvrdo", gematria: 300, primitive: SacredPrimitive::Triangle },
            YarcOp::Uk => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱆ', cyrillic: "ук", canonical: "uk", gematria: 400, primitive: SacredPrimitive::Cross },
            YarcOp::Frto => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱇ', cyrillic: "фърт", canonical: "frto", gematria: 500, primitive: SacredPrimitive::Circle },
            YarcOp::Synapse => OpMeta { op: self, opcode: self as u8, glyph: 'Ⱏ', cyrillic: "синтез", canonical: "synapse", gematria: 777, primitive: SacredPrimitive::Stream },
        }
    }

    pub fn from_glyph(ch: char) -> Option<Self> {
        match ch {
            'Ⰰ' | 'ⰰ' => Some(YarcOp::Az),
            'Ⰱ' | 'ⰱ' => Some(YarcOp::Buki),
            'Ⰲ' | 'ⰲ' => Some(YarcOp::Vede),
            'Ⰳ' | 'ⰳ' => Some(YarcOp::Glagoli),
            'Ⰴ' | 'ⰴ' => Some(YarcOp::Dobro),
            'Ⰵ' | 'ⰵ' => Some(YarcOp::Est),
            'Ⰶ' | 'ⰶ' => Some(YarcOp::Zhivete),
            'Ⰸ' | 'ⰸ' => Some(YarcOp::Zemlya),
            'Ⰹ' | 'ⰹ' | 'Ⰺ' | 'ⰺ' => Some(YarcOp::Izhe),
            'Ⰿ' | 'ⰿ' => Some(YarcOp::Mislite),
            'Ⱂ' | 'ⱂ' => Some(YarcOp::Pokoi),
            'Ⱄ' | 'ⱄ' => Some(YarcOp::Slovo),
            'Ⱅ' | 'ⱅ' => Some(YarcOp::Tvrdo),
            'Ⱆ' | 'ⱆ' => Some(YarcOp::Uk),
            'Ⱇ' | 'ⱇ' => Some(YarcOp::Frto),
            'Ⱏ' | 'ⱏ' => Some(YarcOp::Synapse),
            _ => None,
        }
    }

    /// Разпознава както Каноничен YARc ASCII, така и Кирилски ЯАRc ключови думи!
    pub fn from_keyword(word: &str) -> Option<Self> {
        match word {
            "az" | "yarc" | "ядро" | "яарц" | "азъ" => Some(YarcOp::Az),
            "buki" | "frame" | "тип" | "боукы" => Some(YarcOp::Buki),
            "vede" | "vedi" | "веди" => Some(YarcOp::Vede),
            "glagoli" | "emit" | "глаголи" => Some(YarcOp::Glagoli),
            "dobro" | "добро" => Some(YarcOp::Dobro),
            "est" | "ест" => Some(YarcOp::Est),
            "zhivete" | "живете" => Some(YarcOp::Zhivete),
            "zemlya" | "arena" | "земля" => Some(YarcOp::Zemlya),
            "izhe" | "иже" => Some(YarcOp::Izhe),
            "mislite" | "ai" | "мислите" => Some(YarcOp::Mislite),
            "pokoi" | "const" | "покой" => Some(YarcOp::Pokoi),
            "slovo" | "arc" | "слово" => Some(YarcOp::Slovo),
            "tvrdo" | "proof" | "твърдо" | "тврьдо" => Some(YarcOp::Tvrdo),
            "uk" | "ук" => Some(YarcOp::Uk),
            "frto" | "abi" | "фърт" => Some(YarcOp::Frto),
            "synapse" | "синапс" | "синтез" => Some(YarcOp::Synapse),
            _ => None,
        }
    }

    pub fn from_opcode(code: u8) -> Option<Self> {
        match code {
            0x01 => Some(YarcOp::Az),
            0x02 => Some(YarcOp::Buki),
            0x03 => Some(YarcOp::Vede),
            0x04 => Some(YarcOp::Glagoli),
            0x05 => Some(YarcOp::Dobro),
            0x06 => Some(YarcOp::Est),
            0x07 => Some(YarcOp::Zhivete),
            0x08 => Some(YarcOp::Zemlya),
            0x09 => Some(YarcOp::Izhe),
            0x0F => Some(YarcOp::Mislite),
            0x12 => Some(YarcOp::Pokoi),
            0x14 => Some(YarcOp::Slovo),
            0x15 => Some(YarcOp::Tvrdo),
            0x16 => Some(YarcOp::Uk),
            0x17 => Some(YarcOp::Frto),
            0x1F => Some(YarcOp::Synapse),
            _ => None,
        }
    }

    pub fn glyph(self) -> char { self.meta().glyph }
    pub fn canonical(self) -> &'static str { self.meta().canonical }
    pub fn gematria(self) -> u32 { self.meta().gematria }
    pub fn primitive(self) -> SacredPrimitive { self.meta().primitive }
}

impl fmt::Display for YarcOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = self.meta();
        write!(f, "{} [0x{:02X} {} / {}]", m.glyph, m.opcode, m.cyrillic, m.canonical)
    }
}

pub fn is_glagolitic_char(ch: char) -> bool {
    ('\u{2C00}'..='\u{2C5F}').contains(&ch)
}
