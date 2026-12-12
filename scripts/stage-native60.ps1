# Install separately from the VR, Steam and regular ScaryMerge builds.
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$run = Join-Path $root 'run'
$bin = Join-Path $run 'bin-native60'
$profile = Join-Path $run 'data\7952987A\native60'
$launcher = Join-Path $run 'play-native60.bat'
$source = Join-Path $run 'bin-scary'
$exe = Join-Path $root '_target\release\larp.exe'
$original = Get-Content -Raw -LiteralPath "$run\play-scary.bat"
if ($original -notmatch '(?m)^set "GAME=([^"\r\n]+)"') {throw 'Missing installed game path'}
$game = $Matches[1]
if (!(Test-Path -LiteralPath $game -PathType Leaf)) {throw 'Game not found'}
if ((Test-Path -LiteralPath $bin) -or (Test-Path -LiteralPath $launcher)) {throw 'Previous installation present'}
$files = @($exe, "$source\SDL3.dll", "$source\D3D12", "$root\larp-merged\target\shader-replace")
foreach ($file in $files) {
    if (!(Test-Path -LiteralPath $file)) {throw "Missing $file"}
}
New-Item -ItemType Directory -Path $bin | Out-Null
foreach ($file in $files) {
    Copy-Item -LiteralPath $file -Destination $bin -Recurse
}
if (!(Test-Path -LiteralPath $profile)) {New-Item -ItemType Directory -Path $profile | Out-Null}
if (!(Test-Path -LiteralPath "$profile\settings.ini")) {
    Copy-Item -LiteralPath "$PSScriptRoot\native60.ini" -Destination "$profile\settings.ini"
}
$batch = @'
@echo off
setlocal DisableDelayedExpansion
set "ROOT=%~dp0"
set "GAME=__GAME__"
set "LARP_PROFILE=native60"
set "LARP_CACHE_DIR=%ROOT%cache-scary"
set "LARP_DATA_DIR=%ROOT%data"
set "LARP_DLSS_PATH=%ROOT%bin-scary\dlss"
set "LARP_FSR_PATH=%ROOT%bin-scary\fsr"
set "LARP_SHADER_REPLACE=%ROOT%bin-native60\shader-replace"
set "LARP_FRAME_GENERATION=off"
set "LARP_PRELOAD_THREADS=high"
set "LARP_KEEP_WORLD_LOAD=1"
set "LARP_VRS=1"
set "LARP_LOG=info"
set "LARP_SKIP_INTRO=1"
cd /d "%ROOT%" || exit /b 1
if /i "%~1"=="--help" goto help
if not exist "logs" mkdir "logs"
"%ROOT%bin-native60\larp.exe" run "%GAME%" --console series-s --execute > "logs\native60-last.log" 2>&1
exit /b %errorlevel%
:help
"%ROOT%bin-native60\larp.exe" --help
exit /b %errorlevel%
'@
$batch.Replace('__GAME__', $game) -split '\r?\n' | Set-Content -LiteralPath $launcher -Encoding Ascii
