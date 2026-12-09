#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;
#[cfg(legacy_gdi)]
use alloc::vec::Vec;
#[path = "foliage.rs"]
mod foliage;
#[path = "landscape.rs"]
mod landscape;
#[path = "lighting.rs"]
pub mod lighting;
use lighting::{Color, Lighting};
#[path = "wildlife.rs"]
mod wildlife;
pub use wildlife::Animals;
#[path = "wind.rs"]
mod wind;
#[cfg(legacy_gdi)]
use crate::{static_glow, v3, Frame};
#[cfg(not(legacy_gdi))]
use ascii_reef::core::v3;
#[cfg(not(legacy_gdi))]
use ascii_reef::{gpu::Frame, scene::static_glow};
use core::f32::consts::{PI, TAU};
use wind::{Bend, Gust};

pub const HEAVY_SNOW_DENSITY: f32 = 9.0;
const WILDLIFE_DEPTH: f32 = 0.93;

fn tint(rgb: Color, k: f32) -> Color {
    rgb.map(|c| (c as f32 * k) as u8)
}

fn noise(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    ((n ^ (n >> 15)) >> 8) as f32 / 16777216.0
}

#[derive(Clone, Copy)]
struct Bulb {
    x: i32,
    y: i32,
    color: Color,
    phase: f32,
    level: f32,
}

struct WireCell {
    offset: usize,
    bulb: usize,
    falloff: f32,
}

const WIRE_COLOR: Color = [57, 65, 52];

#[derive(Clone, Copy)]
pub struct Effects {
    pub wildlife: Animals,
    pub animated_sky: bool,
    pub snow_density: f32,
    pub santa_period: Option<u32>,
    pub snowman: bool,
    pub wind: f32,
    pub lighting: Lighting,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            animated_sky: true,
            wildlife: Animals::all(true),
            snow_density: 1.0,
            santa_period: Some(45),
            snowman: true,
            wind: 0.78,
            lighting: Lighting::default(),
        }
    }
}

pub struct Tree {
    cols: usize,
    rows: usize,
    base: Vec<u8>,
    cells: Vec<u8>,
    glow: Vec<u8>,
    ambient_glow: Vec<u8>,
    lamps: Vec<Bulb>,
    wire: Vec<WireCell>,
    lamp_radius: f32,
    sky_stars: Vec<(usize, f32, Color)>,
    flakes: Vec<(f32, f32, f32)>,
    star: (i32, i32, f32),
    foreground: Vec<bool>,
    needles: Vec<bool>,
    bends: Vec<Bend>,
    effects: Effects,
}

impl Tree {
    pub fn new(cols: usize, rows: usize, seed: u32, effects: Effects) -> Self {
        let mut tree = Self {
            cols,
            rows,
            base: vec![],
            cells: vec![0; cols * rows * 4],
            ambient_glow: vec![],
            glow: vec![0; cols * rows * 4],
            lamps: vec![],
            wire: vec![],
            lamp_radius: 0.0,
            sky_stars: vec![],
            flakes: vec![],
            star: (0, 0, 0.0),
            foreground: vec![],
            needles: vec![],
            bends: vec![],
            effects,
        };
        let w = cols as f32;
        let h = rows as f32;
        let ground = (h * 0.90).round();
        let height = (h * 0.73).min(w * 0.43).max(1.0);
        tree.lamp_radius = (0.11 * height).clamp(2.2, 6.0);
        let center = (w * 0.5).floor();
        let crown = ground - height - (height * 0.075).round();

        landscape::draw(&mut tree, height, seed);
        let background = tree.cells.clone();
        let trunk = (height * 0.05).round() as i32;
        for y in (ground - height * 0.22) as i32..=ground as i32 {
            for x in -trunk..=trunk {
                tree.put(center as i32 + x, y, b'|', tint([150, 100, 64], 0.55 + noise(x, y, seed) * 0.4));
            }
        }
        let under_branches = tree.cells.clone();
        let mut swing = vec![0.0; cols * rows];
        foliage::draw(&mut tree, center, crown, height, seed, foliage::Distance::Near);
        let foliage = tree.cells.clone();
        for dy in 0..=(height * 0.065).ceil() as i32 {
            tree.put(center as i32, crown.round() as i32 + dy, b'|', [102, 166, 112]);
        }
        for tier in 0..5 {
            let t = tier as f32;
            let half = (height * (0.139 + t * 0.170)).round().max(1.0) as i32;
            let mut last = i32::MIN / 2;
            let spacing = (height * 0.105).round().max(3.0) as i32;
            let first_bulb = tree.lamps.len();
            for x in -half..=half {
                let u = x as f32 / half as f32;
                let y = (crown + height * (0.165 + t * 0.166 + 0.084 * (1.0 - u * u) + 0.025 * u * (t * 1.9).cos()))
                    .round() as i32;
                let xx = center as i32 + x;
                tree.put(xx, y, if u.abs() < 0.45 { b'~' } else { b'-' }, WIRE_COLOR);
                if let Some(offset) = tree.index(xx, y) {
                    let nearest = ((x + half + spacing / 2) / spacing).min(2 * half / spacing);
                    let distance = (x + half - nearest * spacing).abs() as f32 / spacing as f32;
                    tree.wire.push(WireCell {
                        offset,
                        bulb: first_bulb + nearest as usize,
                        falloff: (1.0 - distance).max(0.0),
                    });
                }
                if x - last >= spacing {
                    let index = tree.lamps.len();
                    tree.lamps.push(Bulb {
                        x: xx,
                        y,
                        color: effects.lighting.lamps[(index + tier) % 5],
                        phase: if effects.lighting.pattern == lighting::Pattern::Wave {
                            5.2 * u + 0.65 * t
                        } else {
                            index as f32 * 0.66 + t
                        },
                        level: 0.0,
                    });
                    last = x;
                }
            }
            // Baubles hang below their hooks, between the wires.
            for k in 0..tier + 1 {
                let u = 2.0 * (k as f32 + 0.5) / (tier + 1) as f32 - 1.0;
                let offset = noise(k as i32, tier as i32, seed) - 0.5;
                let x = (center + half as f32 * (u + 0.07 + offset * 0.12)).round() as i32;
                let y =
                    (crown + height * (0.144 + t * 0.162 - 0.035 * u * u + 0.022 * u + offset * 0.043)).round() as i32;
                let color = [[242, 80, 84], [249, 197, 96], [102, 190, 224], [201, 125, 197]][(k + tier) % 4];
                tree.bauble(x, y, (height * (0.025 + 0.009 * ((k + tier) % 3) as f32)).max(0.55), color, &mut swing);
            }
        }
        let radius = (height * 0.074).max(0.75);
        tree.star = (center as i32, (crown - radius * 0.55).round() as i32, radius);
        let branches = tree.cells.clone();
        let ground = ground as i32;
        for (dx, lift, size, color) in
            [(-0.26, 0.0, 0.18, [196, 62, 75]), (0.19, 0.0, 0.14, [71, 167, 155]), (0.38, 0.02, 0.11, [206, 143, 81])]
        {
            let x = (center + dx * height).round() as i32;
            let bottom = ground + (lift * height).round() as i32;
            let half = (size * height / 2.0).round().max(1.0) as i32;
            let top = bottom - (half as f32 * 0.85).round() as i32;
            for y in top..=bottom {
                for xx in x - half..=x + half {
                    let (g, c) = if xx == x {
                        (b'|', [245, 199, 116])
                    } else if y == top || y == bottom {
                        (b'=', color)
                    } else if xx == x - half || xx == x + half {
                        (b'|', color)
                    } else {
                        let fold = (xx - x + half) as f32 / (2 * half) as f32;
                        (if (xx + y) % 4 == 0 { b'+' } else { b'x' }, tint(color, 0.92 - 0.39 * fold))
                    };
                    tree.put(xx, y, g, c);
                }
            }
            tree.put(x - 1, top - 1, b'>', [236, 190, 112]);
            tree.put(x + 1, top - 1, b'<', [236, 190, 112]);
        }
        if effects.snowman {
            tree.draw_snowman((center + height * 1.38).round() as i32, (h * 0.94).round() as i32);
        }
        tree.foreground = tree.cells.chunks_exact(4).zip(background.chunks_exact(4)).map(|(a, b)| a != b).collect();
        tree.needles = tree
            .cells
            .chunks_exact(4)
            .zip(foliage.chunks_exact(4))
            .zip(under_branches.chunks_exact(4))
            .map(|((visible, needle), before)| visible == needle && needle != before)
            .collect();
        tree.ambient_glow = static_glow(cols, rows, &tree.cells);
        if effects.wind > 0.0 {
            for (i, pixel) in tree.cells.chunks_exact(4).enumerate() {
                tree.ambient_glow[i * 4 + 3] = 128;
                let pos = i * 4;
                if pixel != &branches[pos..pos + 4] || pixel == &under_branches[pos..pos + 4] {
                    continue;
                }
                let down = ((i / cols) as f32 - crown) / height;
                let across = ((i % cols) as f32 - center) / height;
                let tip = (across.abs() / (0.12 + down.max(0.0))).min(1.0);
                let pendulum = swing[i];
                let amplitude = (0.98 * tip + 0.60 * pendulum).min(1.23) * effects.wind;
                let delay = 0.60 * down + 0.55 * tip + 0.42 * across + 0.65 * pendulum;
                tree.bends.push(Bend::new(i, amplitude, delay));
            }
        }
        tree.base = tree.cells.clone();
        // A bauble or gift in front of the cable keeps its own color.
        tree.wire.retain(|cell| tree.base[cell.offset..cell.offset + 3] == WIRE_COLOR);
        tree.sky_stars.retain(|&(i, _, color)| {
            !tree.foreground[i / 4] && tree.base[i..i + 3] == color && matches!(tree.base[i + 3] + 32, b'.' | b'+')
        });
        for i in 0..((cols * rows / 95).max(3) as f32 * effects.snow_density).round() as i32 {
            tree.flakes.push((w * noise(i, 71, seed), h * noise(i, 72, seed), noise(i, 73, seed)));
        }
        tree.flakes.sort_by_key(|&(_, _, z)| z > WILDLIFE_DEPTH);
        tree
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.cols && (y as usize) < self.rows)
            .then(|| 4 * (y as usize * self.cols + x as usize))
    }

    fn put(&mut self, x: i32, y: i32, g: u8, c: Color) {
        if let Some(i) = self.index(x, y) {
            self.cells[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], g - 32]);
        }
    }

    fn bauble(&mut self, x: i32, y: i32, r: f32, color: Color, swing: &mut [f32]) {
        self.put(x, y - r.round() as i32 - 1, b'|', [192, 154, 95]);
        for dy in -(r.ceil() as i32)..=r.ceil() as i32 {
            for dx in -((2.0 * r).ceil() as i32)..=(2.0 * r).ceil() as i32 {
                let (nx, ny) = (dx as f32 / (2.0 * r), dy as f32 / r);
                let d = nx * nx + ny * ny;
                if d > 1.0 {
                    continue;
                }
                let nz = (1.0 - d).sqrt();
                let lit = (0.34 + 0.46 * nz - 0.30 * nx - 0.25 * ny).clamp(0.0, 1.0);
                let specular = (-10.0 * ((nx + 0.40).powi(2) + (ny + 0.45).powi(2))).exp();
                let c = tint(color, lit).map(|v| v.saturating_add((specular * 135.0) as u8));
                let g = if dx == 0 && dy == 0 {
                    b'O'
                } else if nx < -0.78 {
                    b'('
                } else if nx > 0.78 {
                    b')'
                } else {
                    b"~=+o08@"[(lit * 6.0) as usize]
                };
                self.put(x + dx, y + dy, g, c);
                if let Some(index) = self.index(x + dx, y + dy) {
                    // The hook follows its branch. The bottom of the ball lags furthest behind.
                    swing[index / 4] = 0.55 + 0.45 * ny;
                }
            }
        }
    }

    fn draw_snowman(&mut self, center: i32, feet: i32) {
        let large = [
            "      ___",
            "     |###|",
            "    _|===|_",
            "     (o,o)",
            "     (:>o)",
            "   \\ ~~~~~~~",
            "    \\(o*:)~/",
            "    (0o*::)",
            "   (00o*:;;)",
            "    '-----'",
        ];
        let small = ["  _#_", "  (o>", " \\~=~/", " ( * )", " '---'"];
        let rows: &[&str] = if self.rows >= 35 && self.cols >= 70 { &large } else { &small };
        let width = rows.iter().map(|s| s.len()).max().unwrap() as i32;
        let left = (center - width / 2).min(self.cols as i32 - width).max(0);
        for (dy, row) in rows.iter().enumerate() {
            let first = row.len() - row.trim_start().len();
            for (dx, ch) in row.bytes().enumerate().skip(first) {
                let color = match ch {
                    b'#' | b'_' | b'|' if dy < 3 => [113, 142, 157],
                    b'=' | b'~' => [234, 83, 81],
                    b'>' => [255, 158, 64],
                    b'*' | b'o' => [144, 183, 204],
                    b'/' | b'\\' => [165, 124, 83],
                    _ => [216, 235, 239],
                };
                self.put(left + dx as i32, feet - rows.len() as i32 + 1 + dy as i32, ch, color);
            }
        }
    }

    fn sky_sprite(&mut self, left: i32, top: i32, rows: &[&str], palette: &[Color]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate().filter(|&(_, ch)| ch != b' ') {
                let (x, y) = (left + dx as i32, top + dy as i32);
                if self.index(x, y).is_some_and(|i| !self.foreground[i / 4]) {
                    self.put(x, y, ch, palette[dy]);
                }
            }
        }
    }

    fn sleigh(&mut self, time: f32) {
        let Some(period) = self.effects.santa_period else { return };
        const FLIGHT: f32 = 12.0;
        if time < 2.0 {
            return;
        }
        let phase = (time - 2.0) % period as f32;
        if phase >= FLIGHT {
            return;
        }
        let progress = phase / FLIGHT;
        let width = 43.0;
        let x = (-width + progress * (self.cols as f32 + width)).round() as i32;
        let y = (self.rows as f32 * (0.22 - 0.075 * (progress * PI).sin())).round() as i32 - 2;
        const SLED: &[&str] = &["    .-^*", "   (o))", " .--{##\\   _/", " \\_______).'", "  '======='"];
        const COLORS: &[Color] = &[[248, 118, 105], [246, 224, 195], [226, 99, 90], [211, 115, 95], [241, 197, 126]];
        self.sky_sprite(x, y, SLED, COLORS);
        for n in 0..2 {
            let stride = time * 4.5 + n as f32 * 2.0;
            let legs = if stride.sin() > 0.0 { "  /|  /|" } else { "  \\|  \\\\" };
            let deer = ["       \\Y/", "     __/o>", " ~=(___/", legs];
            let dx = x + 15 + n * 14;
            let dy = y - 1 - n + i32::from(stride.cos() > 0.5);
            self.sky_sprite(dx - 3, dy + 2, &["---"], &[[178, 153, 113]]);
            self.sky_sprite(dx, dy, &deer, &[[238, 203, 147], [231, 190, 140], [206, 155, 110], [212, 167, 125]]);
        }
    }

    fn halo(&mut self, x: i32, y: i32, r: f32, c: Color, power: f32) {
        let span = r.ceil() as i32;
        let emission = *c.iter().max().unwrap() as f32 / 255.0;
        for dy in -span..=span {
            for dx in -2 * span..=2 * span {
                if let Some(i) = self.index(x + dx, y + dy) {
                    let d = ((dx as f32 * 0.5).powi(2) + (dy as f32).powi(2)).sqrt() / r;
                    if d >= 1.0 {
                        continue;
                    }
                    let strength = power * (1.0 - d).powi(2);
                    let rgb = tint(c, strength);
                    let lit_needle = self.needles[i / 4] && self.cells[i + 3] == self.base[i + 3];
                    for (channel, value) in rgb.into_iter().enumerate() {
                        self.glow[i + channel] = self.glow[i + channel].saturating_add(value);
                        if lit_needle {
                            let leaf = self.cells[i + channel] as f32;
                            self.cells[i + channel] =
                                (leaf + (c[channel] as f32 - leaf) * (emission * strength).min(0.90)) as u8;
                        } else if self.foreground[i / 4] && self.base[i + 3] != 0 && (dx != 0 || dy != 0) {
                            self.cells[i + channel] = self.cells[i + channel].saturating_add(value / 3);
                        }
                    }
                }
            }
        }
    }

    fn snowfall(&mut self, flakes: core::ops::Range<usize>, time: f32, gust: &Gust) {
        let w = self.cols as f32;
        let h = self.rows as f32;
        let heavy_snow = self.effects.snow_density >= HEAVY_SNOW_DENSITY;
        let fall_speed = if heavy_snow { 1.48 } else { 1.0 };
        let foreground_depth = if heavy_snow { 0.76 } else { 0.90 };
        for i in flakes {
            let (sx, sy, z) = self.flakes[i];
            let drift = self.effects.wind * gust.travel * (0.045 + 0.10 * z) * h;
            let x = (sx + time * (0.2 + z) + drift + 1.8 * (time * 0.36 + sy).sin()).rem_euclid(w) as i32;
            let y = (sy + time * fall_speed * (0.035 + 0.075 * z) * h).rem_euclid(h) as i32;
            if !self.foreground[y as usize * self.cols + x as usize] || z > foreground_depth {
                let flake = if z > 0.86 {
                    b'*'
                } else if heavy_snow && z > 0.63 {
                    b'+'
                } else {
                    b'.'
                };
                self.put(x, y, flake, tint([192, 222, 231], 0.34 + 0.60 * z));
            }
        }
    }

    pub fn frame(&mut self, time: f32) -> Frame<'_> {
        self.cells.copy_from_slice(&self.base);
        self.glow.copy_from_slice(&self.ambient_glow);
        let gust = Gust::at(time);
        for bend in &self.bends {
            bend.apply(&gust, &mut self.glow);
        }
        if self.effects.animated_sky {
            landscape::night_sky(self, time);
        }
        self.sleigh(time);
        let animals = self.effects.wildlife;
        if animals.fox || animals.hare || animals.squirrel {
            let split = self.flakes.partition_point(|&(_, _, z)| z <= WILDLIFE_DEPTH);
            self.snowfall(0..split, time, &gust);
            wildlife::draw(self, time);
            self.snowfall(split..self.flakes.len(), time, &gust);
        } else {
            self.snowfall(0..self.flakes.len(), time, &gust);
        }
        let light = self.effects.lighting;
        for i in 0..self.lamps.len() {
            let bulb = self.lamps[i];
            let pulse = light.pattern.brightness(time * light.speed, bulb.phase);
            self.lamps[i].level = pulse;
            self.halo(bulb.x, bulb.y, self.lamp_radius * (0.68 + 0.32 * pulse), bulb.color, 0.25 + 1.85 * pulse);
        }
        for cell in &self.wire {
            let bulb = self.lamps[cell.bulb];
            let i = cell.offset;
            if self.cells[i + 3] == self.base[i + 3] {
                self.cells[i..i + 3].copy_from_slice(&tint(bulb.color, (0.32 + 0.68 * bulb.level) * cell.falloff));
            }
        }
        for i in 0..self.lamps.len() {
            let bulb = self.lamps[i];
            if bulb.level > 0.55 && self.rows >= 34 && self.cols >= 90 {
                for (dx, side) in [(-1, b'('), (1, b')')] {
                    if let Some(j) = self.index(bulb.x + dx, bulb.y) {
                        if (self.needles[j / 4] || self.base[j..j + 3] == WIRE_COLOR)
                            && self.cells[j + 3] == self.base[j + 3]
                        {
                            self.put(bulb.x + dx, bulb.y, side, tint(bulb.color, 0.35 + 0.65 * bulb.level));
                        }
                    }
                }
            }
            let glyph = if bulb.level > 0.68 {
                b'@'
            } else if bulb.level > 0.28 {
                b'o'
            } else {
                b'.'
            };
            self.put(bulb.x, bulb.y, glyph, tint(bulb.color, 0.25 + 0.75 * bulb.level));
        }
        let (x, y, r) = self.star;
        let pulse = 0.87 + 0.13 * (time * 1.6).sin();
        self.halo(x, y, r * 2.3, self.effects.lighting.topper, pulse);
        // Intersect each ray with the edges of a five-pointed star.
        for dy in -(r.ceil() as i32)..=r.ceil() as i32 {
            for dx in -((2.0 * r).ceil() as i32)..=(2.0 * r).ceil() as i32 {
                let (xx, yy) = (dx as f32 * 0.5, dy as f32);
                let angle = (xx.atan2(-yy) + TAU).rem_euclid(TAU / 5.0);
                let angle = angle.min(TAU / 5.0 - angle);
                let inner = 0.43;
                let limit = r * inner * (PI / 5.0).sin() / (inner * (PI / 5.0 - angle).sin() + angle.sin());
                if xx.hypot(yy) <= limit + 0.14 {
                    self.put(
                        x + dx,
                        y + dy,
                        if dx == 0 && dy == 0 {
                            b'@'
                        } else if dx == 0 {
                            b'|'
                        } else {
                            b'*'
                        },
                        tint(self.effects.lighting.topper, pulse),
                    );
                }
            }
        }
        Frame {
            cols: self.cols,
            rows: self.rows,
            cells: &self.cells,
            glow: &self.glow,
            time,
            horizontal_motion: self.effects.wind > 0.0,
            background: (v3(0.022, 0.035, 0.075), v3(0.047, 0.092, 0.115)),
        }
    }
}

#[cfg(test)]
mod winter_tests {
    use super::*;
    #[test]
    fn sky_moves_between_flights_and_respects_the_foreground_and_switch() {
        for (w, h) in [(60, 25), (192, 60), (80, 100)] {
            let effects = Effects { santa_period: None, snow_density: 0.0, wind: 0.0, ..Effects::default() };
            let mut live = Tree::new(w, h, 25, effects);
            let mut still = Tree::new(w, h, 25, Effects { animated_sky: false, ..effects });
            let first = live.frame(18.0).cells.to_vec();
            let static_first = still.frame(18.0).cells.to_vec();
            live.frame(26.0);
            still.frame(26.0);
            let mut sky_changes = 0;
            assert_eq!(live.glow, still.glow);
            for i in 0..w * h {
                let p = 4 * i..4 * i + 4;
                if live.foreground[i] || i / w > 7 * h / 10 {
                    assert_eq!(live.cells[p.clone()], still.cells[p.clone()]);
                } else if i % w < w / 4
                    && i / w < h / 3
                    && live.base[4 * i + 3] == 0
                    && live.cells[4 * i + 3] != 0
                    && first[p.clone()] != live.cells[p.clone()]
                {
                    assert!(b".:|/-~".contains(&(live.cells[4 * i + 3] + 32)));
                    assert_eq!(static_first[p.clone()], still.cells[p]);
                    sky_changes += 1;
                }
            }
            assert!(sky_changes > w / 4);
        }
    }
    #[test]
    fn all_three_animals_move_in_the_glade_and_stay_behind_the_tree() {
        for (w, h) in [(60, 25), (192, 60), (80, 100)] {
            let effects = Effects { santa_period: None, snow_density: 0.0, ..Effects::default() };
            let mut forest = Tree::new(w, h, 25, effects);
            let mut empty = Tree::new(w, h, 25, Effects { wildlife: Animals::all(false), ..effects });
            let mut first_visible = [Vec::new(), Vec::new(), Vec::new()];
            let mut moved = [false; 3];
            for tick in 0..36 {
                let t = 0.2 + tick as f32 * 1.17;
                forest.frame(t);
                empty.frame(t);
                let mut positions = [Vec::new(), Vec::new(), Vec::new()];
                for (i, (a, b)) in forest.cells.chunks_exact(4).zip(empty.cells.chunks_exact(4)).enumerate() {
                    if a == b {
                        continue;
                    }
                    assert!(!forest.foreground[i]);
                    for (n, fur) in [[224, 130, 77], [197, 207, 216], [206, 145, 99]].iter().enumerate() {
                        if &a[..3] == fur {
                            positions[n].push(i);
                        }
                    }
                }
                for n in 0..3 {
                    if positions[n].len() >= 3 {
                        if first_visible[n].is_empty() {
                            first_visible[n] = std::mem::take(&mut positions[n]);
                        } else if positions[n] != first_visible[n] {
                            moved[n] = true;
                        }
                    }
                }
            }
            assert_eq!(moved, [true; 3], "visible motion in {w}x{h}");
        }
    }

    #[test]
    fn each_animal_is_drawn_only_when_selected() {
        for bits in 0..8 {
            let wildlife = Animals { squirrel: bits & 1 != 0, fox: bits & 2 != 0, hare: bits & 4 != 0 };
            let mut scene = Tree::new(
                192,
                60,
                25,
                Effects { wildlife, snow_density: 0.0, santa_period: None, ..Effects::default() },
            );
            let frame = scene.frame(0.0);
            for (color, visible) in
                [([206, 145, 99], wildlife.squirrel), ([224, 130, 77], wildlife.fox), ([197, 207, 216], wildlife.hare)]
            {
                assert_eq!(frame.cells.chunks_exact(4).any(|cell| cell[..3] == color), visible, "flags {bits}");
            }
        }
    }

    #[test]
    fn only_nearby_snowflakes_cross_the_animals_faces() {
        for (w, h) in [(105, 29), (192, 60)] {
            let effects =
                Effects { snow_density: HEAVY_SNOW_DENSITY, santa_period: None, wind: 0.0, ..Effects::default() };
            let mut tree = Tree::new(w, h, 25, effects);
            tree.flakes.clear();
            let eyes: Vec<_> = tree
                .frame(0.0)
                .cells
                .chunks_exact(4)
                .enumerate()
                .filter_map(|(i, cell)| (cell == [255, 223, 158, b'@' - 32]).then_some(i))
                .collect();
            assert_eq!(eyes.len(), 3);
            for (depth, glyph) in [(0.72, b'@'), (0.99, b'*')] {
                tree.flakes = eyes
                    .iter()
                    .map(|i| {
                        let y = (i / w) as f32 + 0.5;
                        let x = (i % w) as f32 + 0.5 - 1.8 * y.sin();
                        (x, y, depth)
                    })
                    .collect();
                let cells = tree.frame(0.0).cells;
                for i in &eyes {
                    assert_eq!(cells[4 * i + 3] + 32, glyph);
                }
            }
        }
    }

    #[test]
    fn heavy_snow_covers_more_visible_cells_than_the_previous_storm() {
        for (w, h) in [(60, 25), (192, 60)] {
            let cells = |density| {
                let mut tree = Tree::new(w, h, 25, Effects { snow_density: density, ..Effects::default() });
                tree.frame(8.5).cells.to_vec()
            };
            let dry = cells(0.0);
            let visible =
                |density| cells(density).chunks_exact(4).zip(dry.chunks_exact(4)).filter(|(a, b)| a != b).count();
            assert!(visible(HEAVY_SNOW_DENSITY) > 2 * visible(3.0));
        }
    }

    #[test]
    fn wind_moves_the_canopy_smoothly_and_keeps_ground_anchored() {
        for (w, h) in [(60, 25), (192, 60)] {
            let mut tree = Tree::new(w, h, 25, Effects::default());
            let a = tree.frame(1.0).glow.to_vec();
            let b = tree.frame(1.0 + 1.0 / 30.0).glow.to_vec();
            let shift: Vec<_> = a.chunks_exact(4).zip(b.chunks_exact(4)).map(|(a, b)| a[3].abs_diff(b[3])).collect();
            assert!(shift.iter().any(|&n| n > 0));
            assert!(shift.iter().all(|&n| n <= 6));
            assert!(shift[w * (h - 2)..].iter().all(|&n| n == 0));
        }
    }

    #[test]
    fn custom_steady_lights_color_the_needles_around_them() {
        for (cols, rows) in [(105, 29), (192, 60)] {
            let tree = |color| {
                Tree::new(
                    cols,
                    rows,
                    25,
                    Effects {
                        snow_density: 0.0,
                        lighting: Lighting {
                            lamps: [color; 5],
                            pattern: lighting::Pattern::Steady,
                            ..Lighting::default()
                        },
                        ..Effects::default()
                    },
                )
            };
            let mut red = tree([255, 0, 0]);
            let mut blue = tree([0, 0, 255]);
            red.frame(5.0);
            blue.frame(5.0);
            let colored_needles = red
                .needles
                .iter()
                .zip(red.cells.chunks_exact(4))
                .zip(blue.cells.chunks_exact(4))
                .filter(|((needle, r), b)| **needle && r[0].saturating_sub(b[0]) > 50 && b[2].saturating_sub(r[2]) > 50)
                .count();
            assert!(colored_needles > red.lamps.len());
        }
    }

    #[test]
    fn light_patterns_distinguish_steady_synchronised_and_independent_lamps() {
        use lighting::Pattern::*;
        assert_eq!(Steady.brightness(0.0, 0.1), Steady.brightness(11.0, 5.0));
        assert_eq!(Breathe.brightness(2.0, 0.1), Breathe.brightness(2.0, 5.0));
        for mode in [Wave, Breathe, Twinkle] {
            assert_ne!(mode.brightness(1.0, 0.1), mode.brightness(2.25, 0.1));
        }
        assert_ne!(Twinkle.brightness(1.0, 0.1), Twinkle.brightness(1.0, 5.0));
    }
    #[test]
    fn sleigh_enters_leaves_and_returns_at_selected_interval() {
        let effects = Effects { snow_density: 0.0, santa_period: Some(45), snowman: true, ..Effects::default() };
        let mut flying = Tree::new(180, 60, 7, effects);
        let mut empty = Tree::new(180, 60, 7, Effects { santa_period: None, ..effects });
        for (time, visible) in [(0.0, false), (5.0, true), (17.0, false), (46.0, false), (50.0, true)] {
            assert_eq!(flying.frame(time).cells != empty.frame(time).cells, visible, "t={time}");
        }
    }
    #[test]
    fn snow_and_snowman_can_be_switched_independently() {
        let effects = Effects { snow_density: 0.0, santa_period: None, snowman: false, ..Effects::default() };
        let bare = Tree::new(80, 35, 1, effects);
        let snowman = Tree::new(80, 35, 1, Effects { snowman: true, ..effects });
        let light = Tree::new(80, 35, 1, Effects { snow_density: 0.5, ..effects });
        let heavy = Tree::new(80, 35, 1, Effects { snow_density: HEAVY_SNOW_DENSITY, ..effects });
        assert_ne!(bare.base, snowman.base);
        assert_eq!(light.base, heavy.base);
        assert!(bare.flakes.is_empty() && !light.flakes.is_empty() && heavy.flakes.len() > light.flakes.len());
    }
}
