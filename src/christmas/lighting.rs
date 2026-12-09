#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;
pub type Color = [u8; 3];
pub type Palette = [Color; 5];

pub const PALETTES: [(&str, Palette); 4] = [
    ("Классическая", [[255, 193, 85], [252, 65, 69], [103, 222, 244], [255, 134, 184], [176, 248, 117]]),
    ("Рубин и золото", [[255, 178, 40], [230, 27, 51], [255, 205, 86], [255, 48, 49], [198, 28, 65]]),
    ("Ледяная", [[76, 212, 255], [75, 124, 255], [204, 247, 255], [127, 161, 255], [61, 238, 224]]),
    ("Тёплый белый", [[255, 230, 188], [255, 243, 215], [255, 224, 172], [255, 245, 224], [255, 232, 195]]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Wave,
    Breathe,
    Twinkle,
    Steady,
}

impl Pattern {
    pub const CHOICES: [(Self, &'static str); 4] = [
        (Self::Wave, "Бегущая волна"),
        (Self::Breathe, "Плавное дыхание"),
        (Self::Twinkle, "Мерцание вразнобой"),
        (Self::Steady, "Постоянный свет"),
    ];

    pub fn brightness(self, time: f32, phase: f32) -> f32 {
        match self {
            Self::Wave => (0.5 + 0.5 * (time * 2.0 - phase).cos()).powi(3),
            Self::Breathe => 0.5 + 0.5 * (time * 1.15).cos(),
            Self::Twinkle => {
                let rate = 2.15 + 0.85 * (phase * 3.2).sin();
                let wave = 0.5 + 0.5 * (time * rate + phase * 2.7).cos();
                wave.powi(5)
            }
            Self::Steady => 1.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Lighting {
    pub lamps: Palette,
    pub pattern: Pattern,
    pub speed: f32,
    pub topper: Color,
    pub stars: Color,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            lamps: PALETTES[0].1,
            pattern: Pattern::CHOICES[0].0,
            speed: 1.0,
            topper: [255, 221, 123],
            stars: [168, 199, 223],
        }
    }
}
