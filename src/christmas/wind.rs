//! Two slow waves produce alternating gusts and lulls. The tree responds to
//! their force, while falling snow follows their integrated horizontal travel.
#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;
const SLOW: f32 = 0.81;
const FAST: f32 = 1.57;

pub(super) struct Gust {
    waves: [f32; 4],
    pub travel: f32,
}

impl Gust {
    pub fn at(time: f32) -> Self {
        let (s, c) = (time * SLOW).sin_cos();
        let (v, w) = (time * FAST + 0.72).sin_cos();
        Self { waves: [0.69 * s, 0.69 * c, 0.31 * v, 0.31 * w], travel: -0.69 * c / SLOW - 0.31 * w / FAST }
    }
}

pub(super) struct Bend {
    alpha: usize,
    response: [f32; 4],
}

impl Bend {
    pub fn new(cell: usize, amplitude: f32, delay: f32) -> Self {
        let (s, c) = (delay * SLOW).sin_cos();
        let (v, w) = (delay * FAST).sin_cos();
        Self { alpha: cell * 4 + 3, response: [c, -s, w, -v].map(|n| n * amplitude) }
    }

    pub fn apply(&self, wind: &Gust, glow: &mut [u8]) {
        // The renderer decodes this as a horizontal displacement in text cells.
        let [a, b, c, d] = self.response;
        let [p, q, r, s] = wind.waves;
        let offset = a * p + b * q + c * r + d * s;
        glow[self.alpha] = (128.0 + 96.0 * offset).round() as u8;
    }
}
