# ASCII Christmas Tree

A winter forest drawn in animated ASCII for Windows 10 and 11. Five strands of lights wind around the tree. Snow blows through the branches, woodland animals visit the clearing, and Santa occasionally crosses the sky.

[Download ChristmasTree.scr for Windows x64](https://github.com/vaulthunt3r/ascii-christmas-tree/releases/latest/download/ChristmasTree.scr) · [Инструкция на русском](README.ru.md)

![Animated preview of the Christmas tree in the snowy forest](docs/christmas-tree.webp)

## Run and install

1. Download `ChristmasTree.scr` and keep it in a permanent folder. Double-click it to see the tree full screen. Move the mouse or press a key to leave.
2. Right-click the file and select **Install**. On Windows 11, select **Show more options** first if needed.
3. Select **ASCII Christmas Tree** in Windows Screen Saver Settings and click **Settings**. The settings dialog uses Russian labels. The table below gives their English equivalents.

## Customize the scene

| Control | What it changes |
| --- | --- |
| Гирлянда · Tree lights | Choose a palette or set each of the five colors. Pick a traveling wave, a slow pulse, individual twinkles, or steady lights. Animated modes have five speeds. |
| Звёзды и небо · Stars and sky | Set separate colors for the treetop star and the night sky. Toggle the moving ASCII aurora and twinkling stars. |
| Снегопад · Snowfall | Choose clear skies, light snow, moderate snow, or heavy snowfall with large flakes in the foreground. |
| Ветер · Wind | Choose calm air, a breeze, or gusts. Watch the branches, ornaments, and snow respond. |
| Пролёт Санты · Santa | Switch off the sleigh or bring it back every 20, 45, or 90 seconds. |
| Снеговик / Лесные звери · Snowman and wildlife | Show or hide the snowman, squirrel, fox, and hare individually. |
| Мелодия · Music | Play the original Christmas bells or *Snowlight*, a quiet ambient piano piece. Adjust the volume or switch music off. |
| Зимний лес · Forest ambience | Add wind in the pines, creaking branches, and falling snow. The forest has its own switch and volume, so it can play on its own. |

Click **Предпросмотр** to try the scene and sound in a window. **Сбросить настройки** restores the defaults in the dialog. Click **ОК** to save or **Отмена** to discard changes. The miniature Windows preview is silent.

## Build from source

On Windows, install Rust 1.87 or later and the Visual C++ build tools with a Windows SDK. From the repository root, run:

```powershell
.\build.ps1
```

The output is `dist/ChristmasTree.scr`. To run a windowed preview from source, use `cargo run --release --locked -- /w`. To run the Christmas scene's tests, use `cargo test --locked --bin ChristmasTree`.

## Credits and license

The Christmas scene lives in `src/christmas/` and shares the renderer and glyph atlas with [ASCII Reef](https://github.com/SysAdminDoc/ascii-reef). The original aquarium can still be built with `cargo build --release --locked --bin AsciiReef`. The music and forest ambience were composed and synthesized for this project. See [NOTICE](NOTICE) for attribution and [LICENSE](LICENSE) for the MIT license.
