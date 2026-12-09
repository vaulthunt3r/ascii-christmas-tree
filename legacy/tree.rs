#![no_std]
#[macro_use]
extern crate alloc;
use alloc::boxed::Box;
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;

mod math;
#[path = "../src/christmas/scene.rs"]
mod scene;

extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
    fn abort() -> !;
}
struct Heap;
#[global_allocator]
static HEAP: Heap = Heap;
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align().max(core::mem::size_of::<usize>());
        let Some(size) = layout.size().checked_add(align - 1 + core::mem::size_of::<usize>()) else {
            return core::ptr::null_mut();
        };
        let base = malloc(size);
        if base.is_null() {
            return base;
        }
        let addr = base.add(core::mem::size_of::<usize>());
        let aligned = addr.add(addr.align_offset(align));
        (aligned as *mut *mut u8).sub(1).write(base);
        aligned
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        free((p as *mut *mut u8).sub(1).read());
    }
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { abort() }
}

type Rgb = (f32, f32, f32);
fn v3(r: f32, g: f32, b: f32) -> Rgb {
    (r, g, b)
}
#[allow(dead_code)]
pub struct Frame<'a> {
    cols: usize,
    rows: usize,
    cells: &'a [u8],
    glow: &'a [u8],
    time: f32,
    background: (Rgb, Rgb),
    horizontal_motion: bool,
}

#[repr(C)]
pub struct Options {
    snow: u8,
    santa: u8,
    snowman: u8,
    wind: u8,
    palette: u8,
    pattern: u8,
    speed: u8,
    sky: u8,
    squirrel: u8,
    fox: u8,
    hare: u8,
    colors: [[u8; 3]; 7],
}
#[no_mangle]
pub unsafe extern "C" fn tree_new(cols: u32, rows: u32, seed: u32, options: &Options) -> *mut c_void {
    use scene::lighting::{Lighting, Pattern, PALETTES};
    let lights =
        PALETTES.get(options.palette as usize).map(|p| p.1).unwrap_or_else(|| options.colors[..5].try_into().unwrap());
    let e = scene::Effects {
        animated_sky: options.sky != 0,
        wildlife: scene::Animals { squirrel: options.squirrel != 0, fox: options.fox != 0, hare: options.hare != 0 },
        snow_density: [0.0, 0.5, 1.0, scene::HEAVY_SNOW_DENSITY][options.snow as usize],
        santa_period: [None, Some(20), Some(45), Some(90)][options.santa as usize],
        snowman: options.snowman != 0,
        wind: [0.0, 0.78, 1.05][options.wind as usize],
        lighting: Lighting {
            lamps: lights,
            pattern: Pattern::CHOICES[options.pattern as usize].0,
            speed: [0.35, 0.65, 1.0, 1.5, 2.25][options.speed as usize],
            topper: options.colors[5],
            stars: options.colors[6],
        },
    };
    Box::into_raw(Box::new(scene::Tree::new(cols as usize, rows as usize, seed, e))).cast()
}
#[no_mangle]
pub unsafe extern "C" fn tree_colors(palette: u8, out: *mut u8) {
    let p = &scene::lighting::PALETTES[palette as usize].1;
    core::ptr::copy_nonoverlapping(p.as_ptr().cast(), out, 15);
}
#[no_mangle]
pub unsafe extern "C" fn tree_frame(tree: *mut c_void, time: f32, cells: *mut *const u8, glow: *mut *const u8) {
    let frame = (&mut *tree.cast::<scene::Tree>()).frame(time);
    cells.write(frame.cells.as_ptr());
    glow.write(frame.glow.as_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn tree_free(tree: *mut c_void) {
    if !tree.is_null() {
        drop(Box::from_raw(tree.cast::<scene::Tree>()));
    }
}

// GDI paints the night gradient directly. Dynamic bulbs add their light here.
fn static_glow(cols: usize, rows: usize, _: &[u8]) -> alloc::vec::Vec<u8> {
    vec![0; cols * rows * 4]
}
