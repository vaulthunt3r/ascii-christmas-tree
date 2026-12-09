use super::{foliage, noise, tint, Tree};
#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;

fn ridge(u: f32, layer: f32) -> f32 {
    0.57 + 0.15 * layer + 0.047 * (u * 7.7 + layer * 2.4).sin() + 0.035 * (u * 16.0 - layer).cos()
}

// Interpolate between patches so that the marks fade over a bank's shoulder.
fn snow_patch(x: f32, y: f32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let top = noise(ix, iy, seed) * (1.0 - tx) + noise(ix + 1, iy, seed) * tx;
    let bottom = noise(ix, iy + 1, seed) * (1.0 - tx) + noise(ix + 1, iy + 1, seed) * tx;
    top * (1.0 - ty) + bottom * ty
}

pub(super) fn draw(tree: &mut Tree, height: f32, seed: u32) {
    let (w, h) = (tree.cols as f32, tree.rows as f32);
    // A high, cold moon. Craters and the bright limb are glyphs, like the snowbanks.
    let radius = (h * 0.046).min(w * 0.047).max(0.75);
    let (mx, my) = ((w * 0.81).round(), (h * 0.18).round());
    for y in 0..tree.rows as i32 {
        for x in 0..tree.cols as i32 {
            let u = x as f32 / w;
            let v = y as f32 / h;
            let grain = noise(x, y, seed ^ 136);
            let (dx, dy) = ((x as f32 - mx) / (2.0 * radius), (y as f32 - my) / radius);
            let r = dx * dx + dy * dy;
            if r < 1.0 {
                let k = (0.44 + 0.56 * (1.0 - r).sqrt() + 0.18 * dx - 0.15 * dy - 0.19 * grain).clamp(0.0, 1.0);
                tree.put(x, y, b".:ioO08@"[(7.0 * k) as usize], tint([210, 223, 211], k));
            } else if v < ridge(u, 0.0) && grain > 0.989 {
                let color = tint(tree.effects.lighting.stars, 0.46 + 0.43 * noise(y, x, seed));
                tree.put(x, y, if grain > 0.998 { b'+' } else { b'.' }, color);
                if tree.effects.animated_sky {
                    tree.sky_stars.push((
                        4 * (y as usize * tree.cols + x as usize),
                        noise(y, x, seed ^ 51) * core::f32::consts::TAU,
                        color,
                    ));
                }
            }
            if v >= ridge(u, 0.0) {
                let across = (x as f32 - (w * 0.5).floor()) * 0.5 / height;
                let down = (y as f32 - (h * 0.90).round()) / height;
                let bank = snow_patch(across * 3.6, down * 5.2, seed ^ 185);
                let shoulder = snow_patch(across * 8.4 + 0.8, down * 10.0, seed ^ 329);
                let crest = (down * 40.0 + 8.0 * bank + 1.9 * shoulder).cos();
                let mark = 0.52 * crest + 0.75 * shoulder + 0.30 * grain;
                let glyph = if mark > 1.04 && grain > 0.38 {
                    if grain > 0.77 {
                        b'~'
                    } else {
                        b'-'
                    }
                } else if mark > 0.74 {
                    if grain > 0.47 {
                        b','
                    } else {
                        b'.'
                    }
                } else if grain < 0.12 + 0.20 * bank {
                    b'.'
                } else {
                    b' '
                };
                // The moon is high on the right: a broad shadow extends to the left
                // of the canopy, and a shorter contact shadow roots the trunk.
                let shade = |cx: f32, cy: f32, rx: f32, ry: f32| {
                    (-(((across - cx) / rx).powi(2) + ((down - cy) / ry).powi(2))).exp()
                };
                let shadow = 0.48 * shade(-0.19, 0.035, 0.45, 0.088) + 0.42 * shade(0.0, 0.014, 0.14, 0.044);
                let light = (0.44 + 0.34 * shoulder + 0.14 * crest + 0.08 * grain) * (1.0 - shadow);
                tree.put(x, y, glyph, tint([118, 168, 192], light));
            }
        }
    }
    // Two staggered stands of trees, each rooted on its own contour.
    for layer in 0..2 {
        let l = layer as f32;
        let mut x = -height * 0.23;
        let mut i = 0;
        while x < w + height * 0.24 {
            let variant = noise(i, layer, seed ^ 198);
            let distance_from_tree = ((x / w - 0.5).abs() * 2.0).min(1.0);
            let size =
                (height * (0.09 + 0.065 * l) * (0.72 + 1.20 * variant) * (0.78 + 0.75 * distance_from_tree)).max(2.0);
            let ground = h * ridge(x / w, l);
            let fir_width = size * (0.38 + 0.22 * variant);
            let distance = if layer == 0 { foliage::Distance::Far } else { foliage::Distance::Middle };
            let fir_seed = seed ^ (i as u32).wrapping_mul(0x85ebca6b) ^ (layer as u32 + 1);
            let top = ground - size;
            for y in top.round() as i32..=ground.round() as i32 {
                tree.put(x.round() as i32, y, b'|', if layer == 0 { [38, 49, 56] } else { [61, 65, 62] });
            }
            foliage::draw(tree, x, top, size, fir_seed, distance);
            tree.put(
                x.round() as i32,
                top.round() as i32,
                b'^',
                if layer == 0 { [47, 73, 83] } else { [69, 109, 101] },
            );
            x += fir_width * (1.05 + 0.6 * noise(layer, i, seed)).max(1.0);
            i += 1;
        }
    }
}

/// The lower hem follows the contour. Above it, spaced strokes form the pleats.
pub(super) fn night_sky(tree: &mut Tree, time: f32) {
    for &(i, phase, color) in &tree.sky_stars {
        let light = 0.84 + 0.16 * (time * (0.65 + 0.21 * phase.sin()) + phase).sin();
        tree.cells[i..i + 3].copy_from_slice(&tint(color, light));
    }
    let h = tree.rows as f32;
    for x in 0..tree.cols {
        let u = (x as f32 + 0.5) / tree.cols as f32;
        let curve = 0.245 + 0.085 * (u * 7.4 + time * 0.14).sin() + 0.028 * (u * 18.0 - time * 0.18).cos();
        let ray = 0.5 + 0.5 * (u * 74.0 + 2.5 * (u * 12.0 - time * 0.27).sin() + time * 0.43).cos();
        let height = 0.097 + 0.065 * ray;
        let brightness = 0.49 + 0.28 * (u * 11.0 - time * 0.22).cos() + 0.20 * ray;
        let bottom = ((curve + 0.035) * h).ceil().min(h) as usize;
        let folds = u * 87.0 + 3.2 * (u * 12.0 + time * 0.12).sin();
        for y in ((curve - height) * h).max(0.0) as usize..bottom {
            let i = 4 * (y * tree.cols + x);
            if tree.base[i + 3] != 0 || tree.foreground[i / 4] {
                continue;
            }
            let above = curve * h - (y as f32 + 0.5);
            let rise = above / (height * h);
            let fold = 0.5 + 0.5 * (folds + rise * (1.8 + 2.7 * ray) - time * 0.31).cos();
            let intensity = brightness * (1.0 - rise.max(0.0)) * (0.40 + 0.60 * fold);
            let glyph = if above.abs() <= 0.5 {
                if ray > 0.52 {
                    b'~'
                } else {
                    b'-'
                }
            } else if above < 0.0 || intensity < 0.085 || fold < 0.28 {
                continue;
            } else if rise > 0.54 {
                b'.'
            } else if fold > 0.85 {
                if ray < 0.43 {
                    b'/'
                } else {
                    b'|'
                }
            } else {
                b':'
            };
            let violet = ((rise - 0.18) * 1.9).clamp(0.0, 1.0);
            let color = [(60.0 + 95.0 * violet) as u8, (210.0 - 86.0 * violet) as u8, (173.0 + 32.0 * violet) as u8];
            tree.put(x as i32, y as i32, glyph, tint(color, 0.21 + 0.56 * intensity));
        }
    }
}
