//! Project a whorl of fir branches onto the ASCII grid. Each branch carries
//! paired needle sprays. The depth buffer keeps the nearer needles and snow.
use super::{noise, tint, Tree};
#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;
#[cfg(legacy_gdi)]
use alloc::vec::Vec;
use core::f32::consts::TAU;

#[derive(Clone, Copy)]
pub(super) enum Distance {
    Near,
    Middle,
    Far,
}

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
}

struct Crown<'a> {
    tree: &'a mut Tree,
    depth: Vec<f32>,
    left: i32,
    upper: i32,
    width: usize,
    lower: i32,
    distance: Distance,
    center: f32,
    top: f32,
    height: f32,
    seed: u32,
}

impl Crown<'_> {
    fn accent_branch_tips(&mut self) {
        let span = (self.height * 0.05).round().clamp(1.0, 3.0) as usize;
        for (row, depths) in self.depth.chunks_exact(self.width).enumerate() {
            let Some(left) = depths.iter().position(|z| z.is_finite()) else { continue };
            let right = depths.iter().rposition(|z| z.is_finite()).unwrap();
            for (edge, step, slash) in [(left, 1isize, b'/'), (right, -1, b'\\')] {
                let x = self.left + edge as i32;
                // A one-cell leader and crowns clipped by the screen have no visible sloping edge here.
                if (self.center - x as f32) * (step as f32) < 1.0 || x == 0 || x + 1 == self.tree.cols as i32 {
                    continue;
                }
                for k in 0..span.min((right - left + 1) / 2) {
                    let col = (edge as isize + step * k as isize) as usize;
                    if !depths[col].is_finite()
                        || (k > 0 && row > 0 && self.depth[(row - 1) * self.width + col].is_finite())
                    {
                        break;
                    }
                    let x = self.left + col as i32;
                    let y = self.upper + row as i32;
                    let gain = 0.84 + 0.16 * noise(x, y, self.seed);
                    let rim = if step > 0 { [155, 219, 179] } else { [116, 187, 160] };
                    self.tree.put(x, y, slash, tint(rim, gain));
                }
            }
        }
    }

    // A tapered, rounded spray. Coordinates are in physical row heights;
    // each text column is half as wide as a row is tall.
    fn spray(&mut self, a: Point, b: Point, radius: f32, tone: f32, snowy: bool) {
        let sx = self.center * 0.5 + a.x;
        let sy = self.top + a.y + a.z * 0.17;
        let dx = b.x - a.x;
        let dy = b.y - a.y + (b.z - a.z) * 0.17;
        let length2 = (dx * dx + dy * dy).max(0.0001);
        let length = length2.sqrt();
        let left = ((2.0 * (sx + dx.min(0.0) - radius)).floor() as i32).max(self.left);
        let right = ((2.0 * (sx + dx.max(0.0) + radius)).ceil() as i32).min(self.left + self.width as i32 - 1);
        let upper = ((sy + dy.min(0.0) - radius).floor() as i32).max(self.upper);
        let lower = ((sy + dy.max(0.0) + radius).ceil() as i32).min(self.lower - 1);
        for y in upper..=lower {
            for x in left..=right {
                let (px, py) = (x as f32 * 0.5 - sx, y as f32 - sy);
                let t = ((px * dx + py * dy) / length2).clamp(0.0, 1.0);
                let r = (radius * (0.43 + 0.64 * (core::f32::consts::PI * t).sin()) * (1.0 - 0.32 * t)).max(0.33);
                let ox = (px - t * dx) / r;
                let oy = (py - t * dy) / r;
                let d = ox * ox + oy * oy;
                if d > 1.0 {
                    continue;
                }
                let round = (1.0 - d).sqrt();
                let z = a.z + (b.z - a.z) * t + round * r;
                let i = (y - self.upper) as usize * self.width + (x - self.left) as usize;
                if z <= self.depth[i] {
                    continue;
                }
                self.depth[i] = z;
                let grain = noise(x, y, self.seed);
                let light = (tone + 0.23 * round - 0.31 * oy - 0.10 * ox + 0.14 * grain + 0.30 * z / self.height)
                    .clamp(0.0, 1.0);
                let frost = snowy && oy < -0.28 && light + grain * 0.16 > 0.80;
                let g = if frost {
                    b"=+*ovY"[(light * 5.0) as usize]
                } else if d > 0.68 || t > 0.87 {
                    if dy.abs() > dx.abs() * 1.7 {
                        b'|'
                    } else if dy.abs() < length * 0.18 {
                        b'-'
                    } else if dx * dy < 0.0 {
                        b'/'
                    } else {
                        b'\\'
                    }
                } else {
                    b":;ivxYwW%@"[(light * 9.0) as usize]
                };
                let c = if frost {
                    tint([182, 224, 202], 0.45 + 0.49 * light)
                } else {
                    [(21.0 + 76.0 * light) as u8, (49.0 + 150.0 * light) as u8, (54.0 + 82.0 * light) as u8]
                };
                let c = match self.distance {
                    Distance::Near => c,
                    Distance::Middle => [12 + c[0] / 2, 21 + c[1] / 2, 31 + c[2] / 2],
                    Distance::Far => [14 + c[0] / 3, 20 + c[1] / 3, 34 + c[2] / 3],
                };
                self.tree.put(x, y, g, c);
            }
        }
    }
}

pub(super) fn draw(tree: &mut Tree, center: f32, top: f32, height: f32, seed: u32, distance: Distance) {
    // Allocate depth only for this crown, including sprays extending beyond the main spines.
    let left = ((center - 2.0 * height - 2.0).floor() as i32).max(0);
    let right = ((center + 2.0 * height + 2.0).ceil() as i32).min(tree.cols as i32);
    let upper = ((top - 0.3 * height - 2.0).floor() as i32).max(0);
    let lower = ((top + 1.4 * height + 2.0).ceil() as i32).min(tree.rows as i32);
    if right <= left || lower <= upper {
        return;
    }
    let width = (right - left) as usize;
    let depth = vec![f32::NEG_INFINITY; width * (lower - upper) as usize];
    let (tiers, joints, branch_count, aspect, min_radius) = match distance {
        Distance::Near => (13, 9, 7, 1.0, 0.26),
        _ => ((height * 0.48).round().clamp(3.0, 10.0) as i32, 3, 5, 0.56 + 0.22 * noise(0, 0, seed), 0.53),
    };
    let mut crown = Crown { tree, depth, left, upper, width, lower, center, top, height, seed, distance };
    for tier in 0..tiers {
        let u = (tier as f32 + 0.55) / tiers as f32;
        let root_y = height * (0.005 + 0.79 * u);
        let branches = branch_count + tier / 3;
        let whorl = tier as f32 * 2.40;
        for branch in 0..branches {
            let rand = noise(tier, branch, seed);
            let angle = whorl + TAU * (branch as f32 + 0.21 * (rand - 0.5)) / branches as f32;
            let (az, ax) = angle.sin_cos();
            let reach = height * (0.037 + 0.55 * u.powf(0.90)) * (0.90 + 0.14 * rand) * aspect;
            let drop = height * (0.045 + 0.102 * u);
            let spine =
                |t: f32| Point { x: ax * t * reach, y: root_y + drop * (1.5 * t - 0.60 * t * t), z: az * t * reach };
            let tone = 0.26 + 0.17 * az - 0.19 * ax + 0.15 * rand;
            for joint in 0..joints {
                let t = joint as f32 / joints as f32;
                let p = spine(t);
                let radius = min_radius + height * (0.010 + 0.024 * u) * (1.0 - 0.46 * t);
                crown.spray(p, spine(t + 1.0 / joints as f32), radius, tone, false);
                for sign in [-1.0, 1.0] {
                    let spread = reach * (0.075 + 0.22 * (1.0 - t)) * (0.86 + 0.28 * noise(joint, branch + tier, seed));
                    let q = Point {
                        x: p.x + ax * spread * 0.80 - az * sign * spread,
                        z: p.z + az * spread * 0.80 + ax * sign * spread,
                        y: p.y + drop * (0.18 - 0.32 * t) - 0.16 * spread,
                    };
                    crown.spray(p, q, radius * 0.91, tone + 0.07 * t, rand + 0.26 * (joint as f32 * 0.86).sin() > 0.49);
                }
            }
        }
    }
    if matches!(distance, Distance::Near) {
        crown.accent_branch_tips();
    }
}
