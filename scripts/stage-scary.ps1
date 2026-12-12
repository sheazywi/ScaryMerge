# Stage a fresh local build alongside the existing Steam and VR launchers.
param([Parameter(Mandatory)][string]$Game)
$ErrorActionPreference = 'Stop'
$gamePath = (Resolve-Path -LiteralPath $Game).Path
if ($gamePath -match '[%"\r\n]' -or !(Test-Path -LiteralPath $gamePath -PathType Leaf)) {
    throw 'Expected a game executable path suitable for a batch file.'
}
$repo = Split-Path $PSScriptRoot
$root = Split-Path $repo
$run = Join-Path $root 'run'
$bin = Join-Path $run 'bin-scary'
$launcher = Join-Path $run 'play-scary.bat'
$target = Join-Path $root '_target'
$inputs = @(
    "$target\release\larp.exe"
    "$target\x86_64-pc-windows-msvc\release\dxgi.dll"
    "$repo\target\shader-replace"
    "$run\bin\SDL3.dll"
    "$run\bin\D3D12"
    "$run\bin\dlss"
    "$run\bin\fsr"
)
foreach ($path in $inputs) {
    if (!(Test-Path -LiteralPath $path)) { throw "Missing $path" }
}
if ((Test-Path -LiteralPath $bin) -or (Test-Path -LiteralPath $launcher)) {
    throw 'Archive the previous bin-scary and play-scary.bat first. Keep any uw-options.ini.'
}
New-Item -ItemType Directory -Path $bin | Out-Null
foreach ($path in $inputs) { Copy-Item -LiteralPath $path -Destination $bin -Recurse }
$batch = @'
@echo off
setlocal DisableDelayedExpansion
set "ROOT=%~dp0"
set "GAME=__GAME__"
set "LARP_CACHE_DIR=%ROOT%cache-scary"
set "LARP_DATA_DIR=%ROOT%data"
set "LARP_DLSS_PATH=%ROOT%bin-scary\dlss"
set "LARP_FSR_PATH=%ROOT%bin-scary\fsr"
set "LARP_SHADER_REPLACE=%ROOT%bin-scary\shader-replace"
cd /d "%ROOT%" || exit /b 1
if /i "%~1"=="--help" goto help
if not exist "logs" mkdir "logs"
"%ROOT%bin-scary\larp.exe" run "%GAME%" --console series-x --execute > "logs\scary-last.log" 2>&1
exit /b %errorlevel%
:help
"%ROOT%bin-scary\larp.exe" --help
exit /b %errorlevel%
'@
$batch.Replace('__GAME__', $gamePath) -split '\r?\n' | Set-Content -LiteralPath $launcher -Encoding Ascii
