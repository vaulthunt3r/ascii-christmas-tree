#![windows_subsystem = "windows"]

#[path = "../music.rs"]
pub mod music;
mod scene;
mod settings;
mod log {
    pub fn info(message: impl AsRef<str>) {
        eprintln!("{}", message.as_ref());
    }
    pub fn warn(message: impl AsRef<str>) {
        eprintln!("{}", message.as_ref());
    }
}
use settings::Settings;

use ascii_reef::gpu::{burn_in_shift, Gpu, Grid, Theme, WindowTarget, SHIFT_EVERY};
use scene::Tree;
use std::cell::Cell;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::{w, Result, BOOL, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetStockObject, BLACK_BRUSH, HBRUSH, HDC, HMONITOR};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetWindowDpiAwarenessContext, SetThreadDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Copy, Clone, PartialEq, Debug)]
enum Mode {
    Full,
    Window,
    Preview(HWND),
    Settings(Option<HWND>),
    Quit,
}

fn mode(args: &[String]) -> Mode {
    let Some(arg) = args.first() else { return Mode::Settings(None) };
    let (verb, inline) =
        arg.trim_start_matches(['/', '-']).split_once(':').unwrap_or((arg.trim_start_matches(['/', '-']), ""));
    let value = if inline.is_empty() { args.get(1).map(String::as_str).unwrap_or("") } else { inline };
    let handle = value
        .strip_prefix("0x")
        .and_then(|v| usize::from_str_radix(v, 16).ok())
        .or_else(|| value.parse::<usize>().ok())
        .filter(|&n| n != 0)
        .map(|n| HWND(n as *mut _));
    match verb.to_ascii_lowercase().as_str() {
        "s" => Mode::Full,
        "w" => Mode::Window,
        "p" | "l" => handle.map(Mode::Preview).unwrap_or(Mode::Quit),
        "c" => Mode::Settings(handle),
        _ => Mode::Quit,
    }
}

thread_local! {
    static FULL: Cell<bool> = const {Cell::new(false)};
    static ORIGIN: Cell<Option<POINT>> = const {Cell::new(None)};
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let full = FULL.get();
    match msg {
        WM_SETCURSOR if full => {
            SetCursor(None);
            return LRESULT(1);
        }
        WM_MOUSEMOVE if full => {
            let mut p = POINT::default();
            if GetCursorPos(&mut p).is_ok() {
                if let Some(start) = ORIGIN.get() {
                    if (p.x - start.x).abs() > 6 || (p.y - start.y).abs() > 6 {
                        PostQuitMessage(0);
                    }
                } else {
                    ORIGIN.set(Some(p));
                }
            }
        }
        WM_SYSCOMMAND if full && wp.0 & 0xfff0 == 0xf140 => return LRESULT(0),
        WM_KEYDOWN | WM_SYSKEYDOWN if full || wp.0 == 27 => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL
        | WM_DISPLAYCHANGE
            if full =>
        {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn monitor(_: HMONITOR, _: HDC, rect: *mut RECT, data: LPARAM) -> BOOL {
    (*(data.0 as *mut Vec<RECT>)).push(*rect);
    BOOL(1)
}

struct View {
    hwnd: HWND,
    target: WindowTarget,
    grid: Grid,
    tree: Option<Tree>,
    seed: u32,
    preview: bool,
    effects: scene::Effects,
}

impl View {
    fn draw(&mut self, gpu: &Gpu, time: f64) -> Result<bool> {
        let mut rect = RECT::default();
        unsafe {
            GetClientRect(self.hwnd, &mut rect)?;
        }
        if rect.right < 16 || rect.bottom < 16 {
            return Ok(true);
        }
        let (w, h) = (rect.right as u32, rect.bottom as u32);
        self.target.resize(gpu, w, h)?;
        let resized = if self.preview {
            let cw = (h / 64).clamp(2, 4);
            self.grid.layout_cells(gpu, w.div_ceil(cw) as usize, h.div_ceil(cw * 2) as usize, cw)?
        } else {
            self.grid.layout(gpu, w, h, 1.0, 1.0)?
        };
        if resized {
            self.tree = Some(Tree::new(self.grid.cols, self.grid.rows, self.seed, self.effects));
        }
        self.grid.shift = burn_in_shift(time, SHIFT_EVERY, 0);
        if let (Some(tree), Some(rtv)) = (&mut self.tree, self.target.rtv()) {
            self.grid.draw_frame(gpu, tree.frame(time as f32), Theme::Reef, rtv);
        }
        Ok(self.target.present())
    }
}

fn run(mode: Mode, settings: Settings) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let instance = GetModuleHandleW(None)?.into();
        let class = w!("AsciiChristmasTreeSaver");
        let window_class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: class,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&window_class) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let mut rects = Vec::new();
        let (style, ex, parent) = match mode {
            Mode::Full => {
                FULL.set(true);
                let mut p = POINT::default();
                if GetCursorPos(&mut p).is_ok() {
                    ORIGIN.set(Some(p));
                }
                EnumDisplayMonitors(None, None, Some(monitor), LPARAM(&mut rects as *mut Vec<RECT> as isize)).ok()?;
                (WS_POPUP | WS_VISIBLE, WS_EX_TOPMOST | WS_EX_TOOLWINDOW, None)
            }
            Mode::Preview(parent) => {
                SetThreadDpiAwarenessContext(GetWindowDpiAwarenessContext(parent));
                let mut rect = RECT::default();
                GetClientRect(parent, &mut rect)?;
                rects.push(rect);
                (WS_VISIBLE | WS_CHILD | WS_DISABLED, WINDOW_EX_STYLE(0), Some(parent))
            }
            Mode::Window => {
                rects.push(RECT { left: 0, top: 0, right: 1000, bottom: 660 });
                (WS_OVERLAPPEDWINDOW | WS_VISIBLE, WINDOW_EX_STYLE(0), None)
            }
            _ => return Ok(()),
        };
        let gpu = Gpu::new(false)?;
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
        let mut views = Vec::new();
        for (i, r) in rects.into_iter().enumerate() {
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let (x, y) = if mode == Mode::Window { (CW_USEDEFAULT, CW_USEDEFAULT) } else { (r.left, r.top) };
            let hwnd = CreateWindowExW(
                ex,
                class,
                w!("Рождественская ёлка"),
                style,
                x,
                y,
                w,
                h,
                parent,
                None,
                Some(instance),
                None,
            )?;
            let target = WindowTarget::new(&gpu, hwnd, w.max(1) as u32, h.max(1) as u32)?;
            views.push(View {
                hwnd,
                target,
                grid: Grid::new(),
                tree: None,
                seed: seed.wrapping_add(i as u32),
                preview: parent.is_some(),
                effects: settings.effects(),
            });
        }
        let mut players = Vec::new();
        if parent.is_none() {
            for (track, volume) in settings.audio_layers().into_iter().flatten() {
                if let Some(player) = music::Music::start(volume, 0, track) {
                    players.push(player);
                }
            }
        }
        let start = Instant::now();
        let mut msg = MSG::default();
        while !views.is_empty() {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let frame = Instant::now();
            for player in &mut players {
                player.tick();
            }
            for view in &mut views {
                if let Some(parent) = parent {
                    if !IsWindow(Some(parent)).as_bool() {
                        return Ok(());
                    }
                    let mut client = RECT::default();
                    GetClientRect(parent, &mut client)?;
                    if client.right as u32 != view.target.w || client.bottom as u32 != view.target.h {
                        SetWindowPos(
                            view.hwnd,
                            None,
                            0,
                            0,
                            client.right,
                            client.bottom,
                            SWP_NOACTIVATE | SWP_NOZORDER,
                        )?;
                    }
                }
                if !IsIconic(view.hwnd).as_bool() && !view.draw(&gpu, start.elapsed().as_secs_f64())? {
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_secs_f64(1.0 / 30.0).saturating_sub(frame.elapsed()));
        }
    }
    Ok(())
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = mode(&args);
    let result = match mode {
        Mode::Settings(owner) => settings::show(owner),
        Mode::Quit => Ok(()),
        Mode::Window => run(mode, Settings::preview_args(&args[1..]).unwrap_or_else(Settings::load)),
        _ => run(mode, Settings::load()),
    };
    if let Err(error) = result {
        if matches!(mode, Mode::Window | Mode::Settings(_)) {
            unsafe {
                MessageBoxW(None, &HSTRING::from(error.to_string()), w!("Рождественская ёлка"), MB_OK | MB_ICONERROR);
            }
        }
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_windows_screen_saver_switches() {
        let parent = HWND(42 as *mut _);
        for (args, expected) in [
            (vec!["/S"], Mode::Full),
            (vec!["/w"], Mode::Window),
            (vec!["/p", "42"], Mode::Preview(parent)),
            (vec!["/P:0x2a"], Mode::Preview(parent)),
            (vec!["/p:0"], Mode::Quit),
            (vec!["/c:42"], Mode::Settings(Some(parent))),
        ] {
            assert_eq!(mode(&args.into_iter().map(String::from).collect::<Vec<_>>()), expected);
        }
    }

    #[test]
    #[ignore = "requires an interactive Windows audio endpoint"]
    fn both_melodies_play_alongside_the_forest() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        }
        for melody in [
            include_bytes!("../../assets/christmas-bells.m4a").as_slice(),
            include_bytes!("../../assets/snowlight.m4a").as_slice(),
        ] {
            let mut players = [melody, include_bytes!("../../assets/winter-forest.m4a").as_slice()]
                .map(|track| music::Music::start(0.0, 0, track).expect("Media Foundation audio engine"));
            let until = Instant::now() + Duration::from_secs(8);
            while Instant::now() < until && players.iter().any(|p| p.position() < 0.15) {
                for player in &mut players {
                    player.tick();
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(players.iter().all(|p| p.is_playing() && p.position() >= 0.15));
        }
    }

    #[test]
    fn snow_moves_and_lights_change_in_preview_portrait_and_landscape() {
        for (cols, rows) in [(60, 25), (80, 100), (214, 60)] {
            let mut tree = Tree::new(cols, rows, 25, Settings::default().effects());
            let first = tree.frame(0.0);
            let (cells, glow) = (first.cells.to_vec(), first.glow.to_vec());
            let next = tree.frame(1.0);
            assert_ne!(cells, next.cells);
            assert_ne!(glow, next.glow);
            assert!(next.cells.chunks_exact(4).any(|cell| cell[3] == b'O' - 32));
            assert!(next.cells.chunks_exact(4).any(|cell| cell[3] == b'@' - 32));
        }
    }
}
