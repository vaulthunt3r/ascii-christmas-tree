use crate::scene::lighting::{Color, Lighting, Palette, Pattern, PALETTES};
use crate::scene::{Animals, Effects};
use std::process::{Child, Command};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Controls::Dialogs::{ChooseColorW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW};
use windows::Win32::UI::Controls::{CheckDlgButton, IsDlgButtonChecked, BST_CHECKED, BST_UNCHECKED};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

const KEY: PCWSTR = w!("Software\\AsciiChristmasTree");
const VALUE: PCWSTR = w!("SettingsV5");
const MUSIC: i32 = 1101;
const VOLUME: i32 = 1102;
const SNOW: i32 = 1103;
const SANTA: i32 = 1104;
const SNOWMAN: i32 = 1105;
const PREVIEW: i32 = 1106;
const WIND: i32 = 1107;
const PALETTE: i32 = 1110;
const PATTERN: i32 = 1111;
const SPEED: i32 = 1112;
const FIRST_LAMP: i32 = 1120;
const TOPPER: i32 = 1125;
const STARS: i32 = 1126;
const MELODY: i32 = 1130;
const FOREST: i32 = 1131;
const FOREST_VOLUME: i32 = 1132;
const RESET: i32 = 1133;
const ANIMATED_SKY: i32 = 1134;
const SQUIRREL: i32 = 1135;
const FOX: i32 = 1136;
const HARE: i32 = 1137;
const WIND_STRENGTHS: [f32; 3] = [0.0, 0.78, 1.05];
const SPEEDS: [f32; 5] = [0.35, 0.65, 1.0, 1.5, 2.25];
const PREVIOUS_BYTES: usize = 30;
const AUDIO_BYTES: usize = PREVIOUS_BYTES + 3;
const SKY_BYTES: usize = AUDIO_BYTES + 1;
const GROUPED_ANIMAL_BYTES: usize = SKY_BYTES + 1;
const RECORD_BYTES: usize = GROUPED_ANIMAL_BYTES + 2;
const MELODIES: [(&str, &[u8]); 2] = [
    ("Колокольчики", include_bytes!("../../assets/christmas-bells.m4a")),
    ("Свет в снегу (ambient)", include_bytes!("../../assets/snowlight.m4a")),
];
const FOREST_TRACK: &[u8] = include_bytes!("../../assets/winter-forest.m4a");
const VOLUMES: [u8; 5] = [10, 25, 50, 75, 100];
const DENSITIES: [f32; 4] = [0.0, 0.5, 1.0, crate::scene::HEAVY_SNOW_DENSITY];
const INTERVALS: [Option<u32>; 4] = [None, Some(20), Some(45), Some(90)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    music: bool,
    volume: u8,
    melody: u8,
    forest: bool,
    forest_volume: u8,
    animated_sky: bool,
    wildlife: Animals,
    snow: u8,
    santa: u8,
    snowman: bool,
    wind: u8,
    palette: u8,
    pattern: u8,
    speed: u8,
    custom: Palette,
    topper: Color,
    stars: Color,
}

impl Default for Settings {
    fn default() -> Self {
        let lights = Lighting::default();
        Self {
            music: true,
            volume: 1,
            melody: 0,
            forest: false,
            forest_volume: 1,
            animated_sky: true,
            wildlife: Animals::all(true),
            snow: 2,
            santa: 2,
            snowman: true,
            wind: 1,
            palette: 0,
            pattern: 0,
            speed: 2,
            custom: lights.lamps,
            topper: lights.topper,
            stars: lights.stars,
        }
    }
}

impl Settings {
    fn bytes(self) -> Vec<u8> {
        let mut out = vec![
            self.music as u8,
            self.volume,
            self.snow,
            self.santa,
            self.snowman as u8,
            self.wind,
            self.palette,
            self.pattern,
            self.speed,
        ];
        out.extend(self.custom.into_iter().flatten());
        out.extend(self.topper);
        out.extend(self.stars);
        out.extend([
            self.melody,
            self.forest as u8,
            self.forest_volume,
            self.animated_sky as u8,
            self.wildlife.squirrel as u8,
            self.wildlife.fox as u8,
            self.wildlife.hare as u8,
        ]);
        out
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let &[music, volume, snow, santa, snowman, ref rest @ ..] = bytes else { return None };
        if music > 1
            || snowman > 1
            || volume as usize >= VOLUMES.len()
            || snow as usize >= DENSITIES.len()
            || santa as usize >= INTERVALS.len()
        {
            return None;
        }
        let mut s = Self { music: music == 1, volume, snow, santa, snowman: snowman == 1, ..Self::default() };
        if rest.is_empty() {
            return Some(s);
        }
        if let Some(flags) = bytes.get(SKY_BYTES..) {
            s.wildlife = match flags {
                [] => s.wildlife,
                [v @ 0..=1] => Animals::all(*v == 1),
                [squirrel @ 0..=1, fox @ 0..=1, hare @ 0..=1] => {
                    Animals { squirrel: *squirrel == 1, fox: *fox == 1, hare: *hare == 1 }
                }
                _ => return None,
            };
        }
        if bytes.len() >= SKY_BYTES {
            s.animated_sky = match bytes[AUDIO_BYTES] {
                0 => false,
                1 => true,
                _ => return None,
            };
        }
        if bytes.len() >= AUDIO_BYTES {
            let [melody, forest, volume] = bytes[PREVIOUS_BYTES..AUDIO_BYTES].try_into().ok()?;
            if melody as usize >= MELODIES.len() || forest > 1 || volume as usize >= VOLUMES.len() {
                return None;
            }
            (s.melody, s.forest, s.forest_volume) = (melody, forest == 1, volume);
        } else if bytes.len() != PREVIOUS_BYTES {
            return None;
        }
        let (wind, palette, pattern, speed) = (rest[0], rest[1], rest[2], rest[3]);
        if wind as usize >= WIND_STRENGTHS.len()
            || palette as usize > PALETTES.len()
            || pattern as usize >= Pattern::CHOICES.len()
            || speed as usize >= SPEEDS.len()
        {
            return None;
        }
        (s.wind, s.palette, s.pattern, s.speed) = (wind, palette, pattern, speed);
        for (target, rgb) in
            s.custom.iter_mut().chain([&mut s.topper, &mut s.stars]).zip(bytes[9..PREVIOUS_BYTES].chunks_exact(3))
        {
            target.copy_from_slice(rgb);
        }
        Some(s)
    }

    fn lamp_colors(self) -> Palette {
        PALETTES.get(self.palette as usize).map_or(self.custom, |p| p.1)
    }

    pub fn audio_layers(self) -> [Option<(&'static [u8], f64)>; 2] {
        let gain = |index: u8| VOLUMES[index as usize] as f64 / 100.0;
        [
            self.music.then(|| (MELODIES[self.melody as usize].1, gain(self.volume))),
            self.forest.then(|| (FOREST_TRACK, gain(self.forest_volume))),
        ]
    }
    pub fn effects(self) -> Effects {
        Effects {
            wildlife: self.wildlife,
            animated_sky: self.animated_sky,
            snow_density: DENSITIES[self.snow as usize],
            santa_period: INTERVALS[self.santa as usize],
            snowman: self.snowman,
            wind: WIND_STRENGTHS[self.wind as usize],
            lighting: Lighting {
                lamps: self.lamp_colors(),
                pattern: Pattern::CHOICES[self.pattern as usize].0,
                speed: SPEEDS[self.speed as usize],
                topper: self.topper,
                stars: self.stars,
            },
        }
    }

    pub fn load() -> Self {
        [VALUE, w!("SettingsV4"), w!("SettingsV3"), w!("SettingsV2"), w!("SettingsV1")]
            .into_iter()
            .find_map(Self::load_value)
            .unwrap_or_default()
    }

    fn load_value(value: PCWSTR) -> Option<Self> {
        let mut bytes = [0u8; RECORD_BYTES];
        let mut size = bytes.len() as u32;
        let result = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                KEY,
                value,
                RRF_RT_REG_BINARY,
                None,
                Some(bytes.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        if result == ERROR_SUCCESS {
            bytes.get(..size as usize).and_then(Self::decode)
        } else {
            None
        }
    }

    fn save(self) -> Result<()> {
        let bytes = self.bytes();
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                VALUE,
                REG_BINARY.0,
                Some(bytes.as_ptr().cast()),
                bytes.len() as u32,
            )
            .ok()
        }
    }

    pub fn preview_args(args: &[String]) -> Option<Self> {
        let values = args.iter().map(|s| s.parse().ok()).collect::<Option<Vec<u8>>>()?;
        Self::decode(&values)
    }
}

unsafe fn choices(hwnd: HWND, id: i32, items: &[&str], selected: u8) {
    SendDlgItemMessageW(hwnd, id, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
    for item in items {
        let text = HSTRING::from(*item);
        SendDlgItemMessageW(hwnd, id, CB_ADDSTRING, WPARAM(0), LPARAM(text.as_ptr() as isize));
    }
    SendDlgItemMessageW(hwnd, id, CB_SETCURSEL, WPARAM(selected as usize), LPARAM(0));
}

unsafe fn read(hwnd: HWND, colors: Settings) -> Settings {
    let index = |id| SendDlgItemMessageW(hwnd, id, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as u8;
    Settings {
        music: IsDlgButtonChecked(hwnd, MUSIC) == BST_CHECKED.0,
        volume: index(VOLUME),
        melody: index(MELODY),
        forest: IsDlgButtonChecked(hwnd, FOREST) == BST_CHECKED.0,
        forest_volume: index(FOREST_VOLUME),
        animated_sky: IsDlgButtonChecked(hwnd, ANIMATED_SKY) == BST_CHECKED.0,
        wildlife: Animals {
            squirrel: IsDlgButtonChecked(hwnd, SQUIRREL) == BST_CHECKED.0,
            fox: IsDlgButtonChecked(hwnd, FOX) == BST_CHECKED.0,
            hare: IsDlgButtonChecked(hwnd, HARE) == BST_CHECKED.0,
        },
        snow: index(SNOW),
        santa: index(SANTA),
        snowman: IsDlgButtonChecked(hwnd, SNOWMAN) == BST_CHECKED.0,
        wind: index(WIND),
        palette: index(PALETTE),
        pattern: index(PATTERN),
        speed: index(SPEED),
        ..colors
    }
}

struct Dialog {
    settings: Settings,
    preview: Option<Child>,
    chooser_colors: [COLORREF; 16],
}

impl Dialog {
    fn stop_preview(&mut self) {
        if let Some(mut child) = self.preview.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn swatch(settings: Settings, id: i32) -> Color {
    match id {
        TOPPER => settings.topper,
        STARS => settings.stars,
        _ => settings.lamp_colors()[(id - FIRST_LAMP) as usize],
    }
}

fn colorref([r, g, b]: Color) -> COLORREF {
    COLORREF(u32::from_le_bytes([r, g, b, 0]))
}

unsafe fn refresh_swatches(hwnd: HWND, s: Settings) {
    for id in FIRST_LAMP..=STARS {
        if let Ok(control) = GetDlgItem(Some(hwnd), id) {
            let [r, g, b] = swatch(s, id);
            let label = match id {
                TOPPER => "Цвет звезды на макушке".into(),
                STARS => "Цвет звёзд в небе".into(),
                _ => format!("Цвет лампы {}", id - FIRST_LAMP + 1),
            };
            let _ = SetWindowTextW(control, &HSTRING::from(format!("{label}, #{r:02X}{g:02X}{b:02X}")));
            let _ = InvalidateRect(Some(control), None, false);
        }
    }
}

unsafe fn paint_swatch(item: &DRAWITEMSTRUCT, color: Color) {
    let mut rect = item.rcItem;
    let mut state = DFCS_BUTTONPUSH;
    if item.itemState.0 & ODS_SELECTED.0 != 0 {
        state |= DFCS_PUSHED;
    }
    let _ = DrawFrameControl(item.hDC, &mut rect, DFC_BUTTON, state);
    let _ = InflateRect(&mut rect, -4, -4);
    let brush = CreateSolidBrush(colorref(color));
    FillRect(item.hDC, &rect, brush);
    let _ = DeleteObject(brush.into());
    if item.itemState.0 & ODS_FOCUS.0 != 0 {
        let _ = InflateRect(&mut rect, 2, 2);
        let _ = DrawFocusRect(item.hDC, &rect);
    }
}

unsafe fn enable_speed(hwnd: HWND, pattern: u8) {
    if let Ok(control) = GetDlgItem(Some(hwnd), SPEED) {
        let _ = EnableWindow(control, Pattern::CHOICES[pattern as usize].0 != Pattern::Steady);
    }
}

unsafe fn enable_audio(hwnd: HWND, s: Settings) {
    for (id, enabled) in [(MELODY, s.music), (VOLUME, s.music), (FOREST_VOLUME, s.forest)] {
        if let Ok(control) = GetDlgItem(Some(hwnd), id) {
            let _ = EnableWindow(control, enabled);
        }
    }
}

unsafe fn apply_controls(hwnd: HWND, s: Settings) {
    let check = |on| if on { BST_CHECKED } else { BST_UNCHECKED };
    let _ = CheckDlgButton(hwnd, MUSIC, check(s.music));
    let _ = CheckDlgButton(hwnd, FOREST, check(s.forest));
    let _ = CheckDlgButton(hwnd, ANIMATED_SKY, check(s.animated_sky));
    let _ = CheckDlgButton(hwnd, SQUIRREL, check(s.wildlife.squirrel));
    let _ = CheckDlgButton(hwnd, FOX, check(s.wildlife.fox));
    let _ = CheckDlgButton(hwnd, HARE, check(s.wildlife.hare));
    let _ = CheckDlgButton(hwnd, SNOWMAN, check(s.snowman));
    let volumes = ["10 %", "25 %", "50 %", "75 %", "100 %"];
    choices(hwnd, VOLUME, &volumes, s.volume);
    choices(hwnd, MELODY, &MELODIES.map(|m| m.0), s.melody);
    choices(hwnd, FOREST_VOLUME, &volumes, s.forest_volume);
    choices(hwnd, SNOW, &["Выключен", "Лёгкий", "Умеренный", "Сильный"], s.snow);
    choices(hwnd, SANTA, &["Выключен", "Каждые 20 секунд", "Каждые 45 секунд", "Каждые 90 секунд"], s.santa);
    choices(hwnd, WIND, &["Штиль", "Лёгкий", "Порывистый"], s.wind);
    let palettes: Vec<_> = PALETTES.iter().map(|p| p.0).chain(["Своя палитра"]).collect();
    choices(hwnd, PALETTE, &palettes, s.palette);
    choices(hwnd, PATTERN, &Pattern::CHOICES.map(|p| p.1), s.pattern);
    choices(hwnd, SPEED, &["Очень медленно", "Медленно", "Обычная", "Быстро", "Очень быстро"], s.speed);
    enable_speed(hwnd, s.pattern);
    refresh_swatches(hwnd, s);
    enable_audio(hwnd, s);
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if msg == WM_INITDIALOG {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, lp.0);
        apply_controls(hwnd, (*(lp.0 as *const Dialog)).settings);
        return 1;
    }
    if msg == WM_CLOSE {
        let _ = EndDialog(hwnd, 0);
        return 1;
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Dialog;
    if ptr.is_null() {
        return 0;
    }

    if msg == WM_DRAWITEM && lp.0 != 0 {
        let item = &*(lp.0 as *const DRAWITEMSTRUCT);
        let id = item.CtlID as i32;
        if (FIRST_LAMP..=STARS).contains(&id) {
            paint_swatch(item, swatch((*ptr).settings, id));
            return 1;
        }
    }
    if msg != WM_COMMAND {
        return 0;
    }
    let id = (wp.0 & 0xffff) as i32;
    let notification = (wp.0 >> 16) as u32;
    if notification != BN_CLICKED && notification != CBN_SELCHANGE {
        return 0;
    }
    let mut s = read(hwnd, (*ptr).settings);
    match id {
        PALETTE => {
            (*ptr).settings.palette = s.palette;
            refresh_swatches(hwnd, s);
        }
        PATTERN => enable_speed(hwnd, s.pattern),
        FIRST_LAMP..=STARS => {
            let mut chooser = CHOOSECOLORW {
                lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
                hwndOwner: hwnd,
                rgbResult: colorref(swatch(s, id)),
                lpCustColors: (*ptr).chooser_colors.as_mut_ptr(),
                Flags: CC_RGBINIT | CC_FULLOPEN,
                ..Default::default()
            };
            if ChooseColorW(&mut chooser).as_bool() {
                let [r, g, b, _] = chooser.rgbResult.0.to_le_bytes();
                let color = [r, g, b];
                match id {
                    TOPPER => s.topper = color,
                    STARS => s.stars = color,
                    _ => {
                        s.custom = s.lamp_colors();
                        s.custom[(id - FIRST_LAMP) as usize] = color;
                        s.palette = PALETTES.len() as u8;
                        SendDlgItemMessageW(hwnd, PALETTE, CB_SETCURSEL, WPARAM(s.palette as usize), LPARAM(0));
                    }
                }
                (*ptr).settings = s;
                refresh_swatches(hwnd, s);
            }
        }
        MUSIC | FOREST => enable_audio(hwnd, s),
        RESET => {
            (*ptr).stop_preview();
            (*ptr).settings = Settings::default();
            apply_controls(hwnd, (*ptr).settings);
        }
        PREVIEW => {
            (*ptr).stop_preview();
            match std::env::current_exe()
                .and_then(|exe| Command::new(exe).arg("/w").args(s.bytes().into_iter().map(|n| n.to_string())).spawn())
            {
                Ok(child) => (*ptr).preview = Some(child),
                Err(error) => {
                    MessageBoxW(
                        Some(hwnd),
                        &HSTRING::from(format!("Не удалось открыть предпросмотр.\n{error}")),
                        w!("Рождественская ёлка"),
                        MB_ICONERROR,
                    );
                }
            }
        }
        1 => match s.save() {
            Ok(()) => {
                let _ = EndDialog(hwnd, 1);
            }
            Err(error) => {
                MessageBoxW(
                    Some(hwnd),
                    &HSTRING::from(format!("Не удалось сохранить настройки.\n{error}")),
                    w!("Рождественская ёлка"),
                    MB_ICONERROR,
                );
            }
        },
        2 => {
            let _ = EndDialog(hwnd, 0);
        }
        _ => return 0,
    }
    1
}

pub fn show(owner: Option<HWND>) -> Result<()> {
    let mut dialog = Dialog { settings: Settings::load(), preview: None, chooser_colors: [COLORREF(0xffffff); 16] };
    let result = unsafe {
        DialogBoxParamW(
            Some(GetModuleHandleW(None)?.into()),
            PCWSTR(101 as *const u16),
            owner,
            Some(procedure),
            LPARAM(&mut dialog as *mut Dialog as isize),
        )
    };
    dialog.stop_preview();
    if result == -1 {
        Err(windows::core::Error::from_thread())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_settings_keep_their_sound_and_scene_options() {
        let old = Settings::decode(&[0, 4, 3, 0, 0]).unwrap();
        assert_eq!((old.music, old.volume, old.snow, old.santa, old.snowman), (false, 4, 3, 0, false));
        assert_eq!(old.effects().lighting.lamps, Lighting::default().lamps);
        for size in [0, 1, 4, 6, 29, 31] {
            assert!(Settings::decode(&vec![0; size]).is_none());
        }
    }

    #[test]
    fn audio_layers_migrate_and_switch_independently() {
        let mut s = Settings { palette: 2, snow: 3, ..Settings::default() };
        assert_eq!(Settings::decode(&s.bytes()[..PREVIOUS_BYTES]), Some(s));
        assert_eq!(s.audio_layers()[0].unwrap().0.len(), MELODIES[0].1.len());
        assert!(s.audio_layers()[1].is_none());
        s.melody = 1;
        s.forest = true;
        s.forest_volume = 3;
        assert_eq!(Settings::decode(&s.bytes()[..AUDIO_BYTES]), Some(s));
        s.animated_sky = false;
        assert_eq!(Settings::decode(&s.bytes()[..SKY_BYTES]), Some(s));
        s.wildlife = Animals::all(false);
        assert_eq!(Settings::decode(&s.bytes()), Some(s));
        let [Some((music, mg)), Some((forest, fg))] = s.audio_layers() else { panic!("expected two layers") };
        assert_eq!((music.len(), mg, forest.len(), fg), (MELODIES[1].1.len(), 0.25, FOREST_TRACK.len(), 0.75));
        s.music = false;
        assert!(s.audio_layers()[0].is_none() && s.audio_layers()[1].is_some());
        s.forest = false;
        assert!(s.audio_layers().iter().all(Option::is_none));
        for (index, invalid) in [(30, 2), (31, 2), (32, 5), (33, 2), (34, 2), (35, 2), (36, 2)] {
            let mut bytes = s.bytes();
            bytes[index] = invalid;
            assert!(Settings::decode(&bytes).is_none());
        }
    }

    #[test]
    fn animal_selections_round_trip_and_migrate_the_old_switch() {
        for bits in 0..8 {
            let wildlife = Animals { squirrel: bits & 1 != 0, fox: bits & 2 != 0, hare: bits & 4 != 0 };
            let s = Settings { wildlife, snow: 3, ..Settings::default() };
            assert_eq!(Settings::decode(&s.bytes()), Some(s));
            let args = s.bytes().into_iter().map(|v| v.to_string()).collect::<Vec<_>>();
            assert_eq!(Settings::preview_args(&args).unwrap().effects().wildlife, wildlife);
            let old = &s.bytes()[..GROUPED_ANIMAL_BYTES];
            assert_eq!(Settings::decode(old), Some(Settings { wildlife: Animals::all(wildlife.squirrel), ..s }));
            assert!(Settings::decode(&s.bytes()[..RECORD_BYTES - 1]).is_none());
        }
    }

    #[test]
    fn custom_colors_and_speed_round_trip_to_preview_and_storage() {
        let s = Settings {
            palette: PALETTES.len() as u8,
            pattern: 3,
            speed: 4,
            wind: 0,
            custom: [[3, 78, 235]; 5],
            topper: [1, 2, 3],
            stars: [4, 5, 6],
            ..Settings::default()
        };
        assert_eq!(Settings::decode(&s.bytes()), Some(s));
        let args = s.bytes().into_iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(Settings::preview_args(&args), Some(s));
        assert_eq!(s.effects().lighting.lamps, s.custom);
        assert_eq!(s.effects().lighting.pattern, Pattern::Steady);
        assert_eq!(s.effects().wind, 0.0);
    }
}
