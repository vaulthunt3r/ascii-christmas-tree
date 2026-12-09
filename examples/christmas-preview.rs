//! Render a short preview through the same shader as the screen saver.
#[path = "../src/christmas/scene.rs"]
mod scene;

use ascii_reef::gpu::{Gpu, Grid, Offscreen, Theme};
use std::fs::File;
use std::io::BufWriter;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "christmas-preview.png".into());
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let gpu = Gpu::new(true)?;
    let compact = std::env::args().skip(2).any(|arg| arg == "--compact");
    let (w, h): (u32, u32) = if compact { (210, 115) } else { (960, 600) };
    let mut grid = Grid::new();
    if compact {
        grid.layout_cells(&gpu, w.div_ceil(2) as usize, h.div_ceil(4) as usize, 2)?;
    } else {
        grid.layout(&gpu, w, h, 1.0, 1.0)?;
    }
    let target = Offscreen::new(&gpu, w, h)?;
    let mut effects = scene::Effects::default();
    if std::env::args().skip(2).any(|arg| arg == "--heavy-snow") {
        effects.snow_density = scene::HEAVY_SNOW_DENSITY;
    }
    for arg in std::env::args().skip(2) {
        if let Some(name) = arg.strip_prefix("--palette=") {
            effects.lighting.lamps =
                scene::lighting::PALETTES.iter().find(|(label, _)| *label == name).ok_or("Unknown garland palette")?.1;
        } else if let Some(name) = arg.strip_prefix("--pattern=") {
            effects.lighting.pattern = scene::lighting::Pattern::CHOICES
                .iter()
                .find(|(_, label)| *label == name)
                .ok_or("Unknown garland pattern")?
                .0;
        }
    }
    let mut tree = scene::Tree::new(grid.cols, grid.rows, 25, effects);
    let mut png = png::Encoder::new(BufWriter::new(File::create(path)?), w, h);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.set_animated(36, 0)?;
    png.set_frame_delay(1, 12)?;
    let mut writer = png.write_header()?;
    for n in 0..36 {
        assert!(grid.draw_frame(&gpu, tree.frame(5.0 + n as f32 / 12.0), Theme::Reef, target.rtv()));
        let pixels = target.read(&gpu)?;
        let rgb: Vec<u8> = pixels.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
        writer.write_image_data(&rgb)?;
    }
    writer.finish()?;
    Ok(())
}
