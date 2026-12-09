#Requires -Version 5.1
param(
    [string]$ToolBin,
    [string]$Sysroot
)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $out = (New-Item -ItemType Directory -Force target/legacy).FullName
    $clang = 'i686-w64-mingw32-clang'
    $windres = 'i686-w64-mingw32-windres'
    if ($ToolBin) {
        $clang = Join-Path $ToolBin "$clang.exe"
        $windres = Join-Path $ToolBin "$windres.exe"
    }
    $rustArgs = @('--target', 'i686-pc-windows-gnu')
    if ($Sysroot) { $rustArgs += @('--sysroot', $Sysroot) }
    & rustc @rustArgs --edition 2021 --crate-type staticlib --cfg legacy_gdi -C opt-level=2 -C panic=abort -C lto=fat -C codegen-units=1 legacy/tree.rs -o "$out/tree.a"
    if ($LASTEXITCODE) { throw 'Could not compile the portable scene' }
    foreach ($name in 'christmas-bells','snowlight','winter-forest') {
        & ffmpeg -nostdin -hide_banner -loglevel error -y -i "assets/$name.m4a" -ac 1 -ar 22050 -f s16le "$out/$name.pcm"
        if ($LASTEXITCODE) { throw "Could not decode $name" }
    }
    & $windres -I res -I $out -i legacy/legacy.rc -o "$out/resources.o" -O coff
    if ($LASTEXITCODE) { throw 'Could not compile Windows resources' }
    $dist = (New-Item -ItemType Directory -Force dist).FullName
    # Own entry point and system msvcrt import library avoid the toolchain startup
    # code and the Universal CRT, neither of which can be assumed on a clean XP PC.
    $dlltool = if ($ToolBin) { Join-Path $ToolBin 'llvm-dlltool.exe' } else { 'llvm-dlltool' }
    & $dlltool -m i386 -d legacy/msvcrt.def -l "$out/xp-crt.a"
    if ($LASTEXITCODE) { throw 'Could not generate the XP system CRT import library' }
    & $clang -std=c11 -Wall -Wextra -Werror -Os -ffreestanding -fno-stack-protector -nostdlib -fuse-ld=lld '-Wl,--entry,_entry,--subsystem,windows:5.1,--major-os-version,5,--minor-os-version,1,--gc-sections,--no-insert-timestamp' legacy/saver.c legacy/settings.c legacy/audio.c legacy/crt.c "$out/tree.a" "$out/resources.o" -luser32 -lgdi32 -lshell32 -ladvapi32 -lcomdlg32 -lwinmm -lkernel32 "$out/xp-crt.a" -o "$dist/ChristmasTree-Legacy-x86.scr"
    if ($LASTEXITCODE) { throw 'Could not link the legacy screen saver' }
    Write-Host "$dist/ChristmasTree-Legacy-x86.scr"
} finally {
    Pop-Location
}
