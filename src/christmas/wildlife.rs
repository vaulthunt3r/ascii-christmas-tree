use super::{lighting::Color, Tree};
#[cfg(legacy_gdi)]
use crate::math::FloatOps as _;
use core::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animals {
    pub squirrel: bool,
    pub fox: bool,
    pub hare: bool,
}

impl Animals {
    pub fn all(visible: bool) -> Self {
        Self { squirrel: visible, fox: visible, hare: visible }
    }
}

/// Move out and back along the same trail. Each pose is drawn facing right.
fn trail(time: f32, half_period: f32) -> (f32, bool) {
    let phase = (time / half_period).rem_euclid(2.0);
    (1.0 - (phase - 1.0).abs(), phase >= 1.0)
}

fn reflect(ch: u8) -> u8 {
    match ch {
        b'/' => b'\\',
        b'\\' => b'/',
        b'(' => b')',
        b')' => b'(',
        b'>' => b'<',
        b'<' => b'>',
        _ => ch,
    }
}

fn animal(tree: &mut Tree, center: f32, feet: i32, left: bool, rows: &[&str], fur: Color, pale: Color) {
    let width = rows.iter().map(|s| s.len()).max().unwrap_or(0) as i32;
    let x0 = (center.round() as i32 - width / 2).clamp(0, (tree.cols as i32 - width).max(0));
    for (dy, row) in rows.iter().enumerate() {
        let y = feet + 1 - rows.len() as i32 + dy as i32;
        let first = row.len() - row.trim_start().len();
        for (dx, ch) in row.trim_end().bytes().enumerate().skip(first) {
            let x = x0 + if left { width - 1 - dx as i32 } else { dx as i32 };
            let Some(i) = tree.index(x, y) else { continue };
            if tree.foreground[i / 4] {
                continue;
            }
            // A little negative space separates the ears, legs and curled tail
            // from the distant fir needles without clearing a rectangular tile.
            if ch == b' ' {
                for c in &mut tree.cells[i..i + 3] {
                    *c /= 3;
                }
                continue;
            }
            let color = match ch {
                b'@' | b'>' => [255, 223, 158],
                b'%' | b'_' => pale,
                b':' => [220, 151, 140],
                b'#' => super::tint(fur, 0.72),
                _ => fur,
            };
            tree.put(x, y, if left { reflect(ch) } else { ch }, color);
        }
    }
}

pub(super) fn draw(tree: &mut Tree, time: f32) {
    let (w, h) = (tree.cols as f32, tree.rows as f32);
    let small = tree.cols < 90 || tree.rows < 34;
    let sheltered = w < 3.0 * h;

    if tree.effects.wildlife.fox {
        let (walk, left) = trail(time + 4.0, 29.0);
        let stepping = (time * 4.0).sin() > 0.0;
        let fox = [
            r"                /\  /|",
            r" .%%.          /:#\/:|",
            r"  %%%\    _.-~~mmmM@w._",
            r"   \Wmw._/mWWWWmm#%%__/>",
            r"    '~~~/wWW##www%%/",
            r"        \#w/~~~\#w/",
            if stepping { r"        /#|     \#\" } else { r"         \#\   /#|" },
        ];
        let little_fox =
            [r"        /\ /|", r"%%\__.-Ww@w_>", r" \~wWWw##%%/", if stepping { "    /|  /|" } else { r"    |\  |\" }];
        animal(
            tree,
            w * (0.07 + (if sheltered { 0.20 } else { 0.25 }) * walk),
            (h * if sheltered { 0.77 } else { 0.86 }) as i32,
            left,
            if small { &little_fox } else { &fox },
            [224, 130, 77],
            [252, 230, 197],
        );
    }

    if tree.effects.wildlife.hare {
        // Each hop covers one step of the trail and ends with the hare resting.
        let beat = time / 1.55;
        let leap = (beat.fract() / 0.48).min(1.0);
        let (hop, left) = trail(beat.floor() + leap + 2.0, 9.0);
        let airborne = (PI * leap).sin().max(0.0);
        let ears_back = airborne > 0.4;
        let hare = [
            if ears_back { r"    __   __" } else { "       ()  ()" },
            if ears_back { r"    \:\  \:\" } else { "       |:| |:|" },
            if ears_back { r"     \:\__\:\." } else { r"        \:\|:/." },
            r"     .-~~~(w@%.",
            r"  .-/wwWWww%%_)",
            r" (%(wWW##w)%%/",
            if ears_back { r"  \#w/   \%%\" } else { r"   (##w)_%/" },
            if ears_back { r" _/#/     \__)" } else { r"    \____)___)" },
        ];
        let leveret = [
            if ears_back { r"  \: \:" } else { "   () ()" },
            r"    \:/",
            "  .~(@%>",
            "(%Ww)%/",
            if ears_back { "/_/  \\_" } else { " (__)_)" },
        ];
        animal(
            tree,
            w * (0.79 + 0.15 * hop),
            (h * if sheltered { 0.72 } else { 0.81 } - airborne * (h * 0.042).clamp(1.0, 3.0)).round() as i32,
            left,
            if small { &leveret } else { &hare },
            [197, 207, 216],
            [211, 219, 222],
        );
    }

    if tree.effects.wildlife.squirrel {
        // A quick dash followed by a longer pause with the plume upright.
        let beat = (time + 1.7) / 5.3;
        let dash = (beat.fract() / 0.37).min(1.0);
        let (scurry, left) = trail(beat.floor() + dash, 3.0);
        let squirrel = [
            if dash < 1.0 { r".-~~." } else { r" .-~." },
            r"(W(~)   /|",
            r" \W\  .(@>",
            r"  \~(wW%%)",
            if dash < 1.0 { r"    /_/ \_" } else { r"     (__)_" },
        ];
        let kit = [r"(~) /|", r" \w(@>", if dash < 1.0 { r"  /_\_" } else { r"  (__) " }];
        animal(
            tree,
            w * (0.07 + 0.21 * scurry),
            (h * if small { 0.59 } else { 0.66 }).round() as i32,
            left,
            if small { &kit } else { &squirrel },
            [206, 145, 99],
            [230, 178, 129],
        );
    }
}
