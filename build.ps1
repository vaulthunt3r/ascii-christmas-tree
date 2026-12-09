#Requires -Version 5.1
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release --bin ChristmasTree
    if ($LASTEXITCODE -ne 0) { throw "Cargo exited with $LASTEXITCODE" }
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "Could not locate the Cargo output directory" }
    $output = $metadata.target_directory
    if ($env:CARGO_BUILD_TARGET) { $output = Join-Path $output $env:CARGO_BUILD_TARGET }
    $dist = New-Item -ItemType Directory -Path dist -Force
    $scr = Join-Path $dist.FullName 'ChristmasTree.scr'
    Copy-Item -LiteralPath (Join-Path $output 'release/ChristmasTree.exe') -Destination $scr
    Write-Host $scr
} finally {
    Pop-Location
}
