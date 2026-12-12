# Keep installed builds intact. Copy only validated output to new locations.
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot
$root = Split-Path $repo
$run = Join-Path $root 'run'
$bin = Join-Path $run 'bin-reflex'
$packs = Join-Path $run 'shader-packs'
$launcher = Join-Path $run 'play-reflex.bat'
foreach ($path in @($bin, $packs, $launcher)) {
    if (Test-Path -LiteralPath $path) {throw "Already present $path"}
}
$inputs = @(
    "$root\_target\release\larp.exe"
    "$root\_target\x86_64-pc-windows-msvc\release\dxgi.dll"
    "$run\bin\SDL3.dll"
    "$run\bin\D3D12"
    "$run\bin\shader-replace"
    "$run\bin\dlss"
    "$run\bin\fsr"
)
foreach ($path in $inputs) {
    if (!(Test-Path -LiteralPath $path)) {throw "Missing $path"}
}
$batch = Get-Content -LiteralPath "$run\play-scary.bat" -Raw
if ($batch -notmatch 'bin-scary\\larp.exe' -or $batch -notmatch 'scary-last.log') {
    throw 'Expected the ScaryMerge base launcher.'
}
$batch = $batch.Replace('bin-scary\', 'bin-reflex\').Replace('scary-last.log', 'reflex-last.log')
$sets = [ordered]@{combined = "$repo\target\shader-replace"}
foreach ($name in 'larp','vodka','darner','ocean','gim') {
    $base = "$root\scary-variants\$name"
    $out = "$base\target\shader-replace"
    if (!(Test-Path -LiteralPath "$out\complete.txt")) {throw "Incomplete $name"}
    foreach ($src in Get-ChildItem -LiteralPath "$base\shaders\replace" -Filter *.hlsl) {
        if (!(Test-Path -LiteralPath "$out\$($src.BaseName).dxil")) {throw "Missing $name/$src"}
    }
    $sets[$name] = $out
}
foreach ($path in $sets.Values) {
    if (!(Get-ChildItem -LiteralPath $path -Filter '*.dxil' -File)) {throw "No shader programs in $path"}
}
New-Item -ItemType Directory -Path $bin, $packs | Out-Null
foreach ($path in $inputs) { Copy-Item -LiteralPath $path -Destination $bin -Recurse }
foreach ($pair in $sets.GetEnumerator()) {
    Copy-Item -LiteralPath $pair.Value -Destination "$packs\$($pair.Key)" -Recurse
}
Set-Content -LiteralPath "$packs\combined\complete.txt" -Value 'ScaryMerge' -Encoding Ascii
$batch.TrimEnd() -split '\r?\n' | Set-Content -LiteralPath $launcher -Encoding Ascii
