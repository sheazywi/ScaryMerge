# Puts the ScaryMerge setup into a data folder, keeping a .before-scarymerge copy of what was there.
param([Parameter(Mandatory)][string]$Data)
$ErrorActionPreference = 'Stop'
if (Get-Process -Name larp -ErrorAction SilentlyContinue) { throw 'Close the game first.' }
$titles = @(Get-ChildItem $Data -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'settings.ini') })
if (-not $titles) { throw "No settings.ini under $Data. Start the game once first." }
foreach ($title in $titles) {
    $settings = Join-Path $title.FullName 'settings.ini'
    $menu = Join-Path $title.FullName 'menu_style.ini'
    foreach ($file in $settings, $menu) {
        if ((Test-Path $file) -and -not (Test-Path "$file.before-scarymerge")) { Copy-Item $file "$file.before-scarymerge" }
    }
    $text = [IO.File]::ReadAllText($settings)
    foreach ($line in Get-Content (Join-Path $PSScriptRoot 'settings.ini')) {
        if ($line -notmatch '^([a-z0-9_]+) = (.*)$') { continue }
        $key, $value = $matches[1], $matches[2]
        $pattern = "(?m)^$key[ \t]*=[^\r\n]*"
        if ($text -match $pattern) { $text = $text -replace $pattern, "$key = $value" }
        else { $text = $text -replace '(?m)^\[picture\][ \t]*(\r?\n)', "[picture]`$1$key = $value`$1" }
    }
    [IO.File]::WriteAllText($settings, $text)
    Copy-Item (Join-Path $PSScriptRoot 'menu_style.ini') $menu -Force
    "ScaryMerge setup applied to $($title.FullName)"
}
