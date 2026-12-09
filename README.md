# ASCII Christmas Tree

A winter forest drawn in animated ASCII for Windows 10 and 11. Five strands of lights wind around the tree. Snow blows through the branches, woodland animals visit the clearing, and Santa occasionally crosses the sky.

[Windows XP / 7 preview (x86)](https://github.com/vaulthunt3r/ascii-christmas-tree/releases/download/v1.2.0-legacy.1/ChristmasTree-Legacy-x86.scr) · [Windows 10 / 11 (x64)](https://github.com/vaulthunt3r/ascii-christmas-tree/releases/latest/download/ChristmasTree.scr) · [Russian guide](README.ru.md)

![Animated preview of the Christmas tree in the snowy forest](docs/christmas-tree.webp)

## Windows XP and Windows 7 preview

[Download the legacy x86 screen saver](https://github.com/vaulthunt3r/ascii-christmas-tree/releases/download/v1.2.0-legacy.1/ChristmasTree-Legacy-x86.scr) for an SSE2-capable PC. This build targets Windows XP SP3 (32-bit) and Windows 7 SP1 (32-bit or 64-bit). It uses the same animated tree, lights, snow, sleigh, and animals. GDI draws the scene and waveOut plays the two original melodies and forest ambience from embedded PCM audio. The settings dialog is in English.

The x86 binary uses PE subsystem 5.1. Full screen, windowed mode, the Control Panel preview, and the settings dialog were exercised on Windows 11 under WOW64. A user tested the legacy build on Windows XP and confirmed that the screen saver runs. Windows 7 compatibility is still unverified.

## Run and install on Windows 10 or 11

1. Download `ChristmasTree.scr` and keep it in a permanent folder. Double-click it to see the tree full screen. Move the mouse or press a key to leave.
2. Right-click the file and select **Install**. On Windows 11, select **Show more options** first if needed.
3. Select **ASCII Christmas Tree** in Windows Screen Saver Settings and click **Settings**. The settings dialog in v1.2.0 is in Russian.

## Customize the scene

| Control | What it changes |
| --- | --- |
| Tree lights | Choose a palette or set each of the five colors. Pick a traveling wave, a slow pulse, individual twinkles, or steady lights. Animated modes have five speeds. |
| Stars and sky | Set separate colors for the treetop star and the night sky. Toggle the moving ASCII aurora and twinkling stars. |
| Snowfall | Choose clear skies, light snow, moderate snow, or heavy snowfall with large flakes in the foreground. |
| Wind | Choose calm air, a breeze, or gusts. Watch the branches, ornaments, and snow respond. |
| Santa | Switch off the sleigh or bring it back every 20, 45, or 90 seconds. |
| Snowman and wildlife | Show or hide the snowman, squirrel, fox, and hare individually. |
| Music | Play the original Christmas bells or *Snowlight*, a quiet ambient piano piece. Adjust the volume or switch music off. |
| Forest ambience | Add wind in the pines, creaking branches, and falling snow. The forest has its own switch and volume, so it can play on its own. |

You can preview the scene and sound in a window or restore the default settings. Choose OK to save your changes or Cancel to discard them. The miniature Windows preview is silent.

## Build from source

On Windows, install Rust 1.87 or later and the Visual C++ build tools with a Windows SDK. From the repository root, run:

```powershell
.\build.ps1
```

The output is `dist/ChristmasTree.scr`. To run a windowed preview from source, use `cargo run --release --locked -- /w`. To run the Christmas scene's tests, use `cargo test --locked --bin ChristmasTree`.

To build the legacy edition on a modern Windows machine, install Rust with the `i686-pc-windows-gnu` target, LLVM-MinGW with its i686 tools, and FFmpeg. Put the tools on PATH and run `.\build-legacy.ps1`. The output is `dist/ChristmasTree-Legacy-x86.scr`. The executable includes its audio and needs no separate codec.

## Credits and license

The Christmas scene lives in `src/christmas/` and shares the renderer and glyph atlas with [ASCII Reef](https://github.com/SysAdminDoc/ascii-reef). The original aquarium can still be built with `cargo build --release --locked --bin AsciiReef`. The music and forest ambience were composed and synthesized for this project. See [NOTICE](NOTICE) for attribution and [LICENSE](LICENSE) for the MIT license.
