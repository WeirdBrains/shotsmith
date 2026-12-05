# Release build for Windows on the host architecture (x86_64 or aarch64), into dist/:
#   shotsmith-editor-VER-TRIPLE.exe   the editor's standalone exe
#   shotsmith-VER-TRIPLE.exe          the command line's standalone exe
#   shotsmith-VER-TRIPLE.zip          both exes with LICENSE.txt, README.md, the Inter font's license and the
#                                     PowerShell completion script (_shotsmith.ps1)
#   shotsmith-VER-TRIPLE.msi          per-user installer (WiX 7, packaging/windows/shotsmith.wxs)
#   shotsmith-VER-TRIPLE-setup.exe    the same installer as a WiX 7 Burn bundle (packaging/windows/bundle.wxs)
# Needs wix.exe 7.x on PATH with WixToolset.UI.wixext and WixToolset.BootstrapperApplications.wixext in the
# global cache. WiX 7 is used under the Open Source Maintenance Fee EULA v1.1, accepted by WeirdBrains on
# 2026-11-12 (docs/RELEASES.md), so every wix command passes -acceptEula wix7. Nothing is code-signed (no
# Windows signing certificate is set up for WeirdBrains projects).
param([string]$WixVersion = "7.0.1")
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

$meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
$ver = ($meta.packages | Where-Object { $_.name -eq "shotsmith-cli" }).version
$targetDir = $meta.target_directory
switch ($env:PROCESSOR_ARCHITECTURE) {
  "AMD64" { $triple = "x86_64-pc-windows-msvc"; $wixArch = "x64" }
  "ARM64" { $triple = "aarch64-pc-windows-msvc"; $wixArch = "arm64" }
  default { throw "unknown architecture $env:PROCESSOR_ARCHITECTURE" }
}
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
$env:RUSTFLAGS = "$env:RUSTFLAGS --remap-path-prefix=$root=C:\build\shotsmith --remap-path-prefix=$cargoHome=C:\cargo --remap-path-prefix=$env:USERPROFILE=C:\Users\user".Trim()
cargo build --release --locked -p shotsmith-cli -p shotsmith-editor
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$name = "shotsmith-$ver-$triple"
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$stage = Join-Path ([IO.Path]::GetTempPath()) ("shotsmith-dist-" + [guid]::NewGuid())
$src = Join-Path $stage "src"
New-Item -ItemType Directory -Force -Path $src | Out-Null
try {
  Copy-Item (Join-Path $targetDir "release\shotsmith-editor.exe") (Join-Path $src "shotsmith-editor.exe")
  Copy-Item (Join-Path $targetDir "release\shotsmith.exe") (Join-Path $src "shotsmith.exe")
  Copy-Item (Join-Path $root "LICENSE") (Join-Path $src "LICENSE.txt")
  Copy-Item (Join-Path $root "README.md") (Join-Path $src "README.md")
  Copy-Item (Join-Path $root "crates\shotsmith-core\fonts\Inter-OFL.txt") (Join-Path $src "Inter-OFL.txt")
  Copy-Item (Join-Path $root "brand\png\windows\shotsmith.ico") (Join-Path $src "shotsmith.ico")
  & (Join-Path $src "shotsmith.exe") completions powershell --out $src
  if ($LASTEXITCODE -ne 0) { throw "shotsmith completions failed: $LASTEXITCODE" }
  $zipFiles = "shotsmith-editor.exe", "shotsmith.exe", "LICENSE.txt", "README.md", "Inter-OFL.txt", "_shotsmith.ps1" | ForEach-Object { Join-Path $src $_ }

  Copy-Item (Join-Path $src "shotsmith-editor.exe") (Join-Path $dist "shotsmith-editor-$ver-$triple.exe") -Force
  Copy-Item (Join-Path $src "shotsmith.exe") (Join-Path $dist "$name.exe") -Force
  $zipDir = Join-Path $stage $name
  New-Item -ItemType Directory -Force -Path $zipDir | Out-Null
  Copy-Item $zipFiles $zipDir
  Compress-Archive -Path $zipDir -DestinationPath (Join-Path $dist "$name.zip") -Force

  # The installer's license pane needs RTF; made from LICENSE so the two never drift.
  $lines = foreach ($line in ((Get-Content -Raw (Join-Path $root "LICENSE")) -replace "`r", "") -split "`n") {
    $line.Replace('\', '\\').Replace('{', '\{').Replace('}', '\}')
  }
  $rtf = Join-Path $stage "License.rtf"
  [IO.File]::WriteAllText($rtf, "{\rtf1\ansi\deff0{\fonttbl{\f0\fswiss Segoe UI;}}\f0\fs18 " + ($lines -join "\par`r`n") + "}", [Text.Encoding]::ASCII)

  $wix = (Get-Command wix.exe).Source
  $have = (& $wix --version).Trim()
  if (-not $have.StartsWith($WixVersion)) { throw "wix.exe is $have, expected $WixVersion" }
  $msi = Join-Path $dist "$name.msi"
  & $wix build -nologo -acceptEula wix7 -arch $wixArch -ext "WixToolset.UI.wixext/$WixVersion" `
    -d "Source=$src" -d "ProductVersion=$ver" -d "LicenseRtf=$rtf" -culture en-US -pdbtype none `
    -o $msi (Join-Path $root "packaging\windows\shotsmith.wxs")
  if ($LASTEXITCODE -ne 0) { throw "wix build (msi) failed: $LASTEXITCODE" }
  & $wix build -nologo -acceptEula wix7 -arch $wixArch -ext "WixToolset.BootstrapperApplications.wixext/$WixVersion" `
    -d "Source=$src" -d "ProductVersion=$ver" -d "LicenseRtf=$rtf" -d "Msi=$msi" -pdbtype none `
    -o (Join-Path $dist "$name-setup.exe") (Join-Path $root "packaging\windows\bundle.wxs")
  if ($LASTEXITCODE -ne 0) { throw "wix build (bundle) failed: $LASTEXITCODE" }
} finally {
  Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
}
Get-ChildItem $dist | Format-Table Name, Length
