# Real check of the Godot export with Godot 4 (Windows PowerShell 5.1 or PowerShell 7).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\godot-check\check.ps1 [-Godot <Godot.exe>] [-Out <folder>] [-NoRender] [-LienzoShots]
#
# 1. `cargo test godot_check_export -- --ignored` exports every built-in template, the sample designs and a few
#    hand-made designs (every kind, hostile names, portrait + safe area) into a fresh Godot project in <Out>\project.
# 2. `Godot --headless --import` imports the pictures, fonts and SVG icons.
# 3. `Godot --headless --script res://check.gd` loads and instantiates every scene, checks the scripts and the @onready
#    references and runs every generated handler. The step fails on any parse / load / script error in the log.
# 4. Unless -NoRender: `Godot --script res://render.gd` (with a window) renders every scene to <Out>\godot\*.png, and
#    the portrait layout of the templates to <Out>\godot\*-portrait.png.
# 5. With -LienzoShots: Lienzo's own window is captured for every template (target\release\lienzo-ui.exe --screenshot)
#    into <Out>\lienzo\, to compare by eye with the Godot renders.
# Exit code 0 when everything passed.
param(
    [string]$Godot = "$env:USERPROFILE\Documents\Godot_v4.7.2-stable_win64.exe\Godot.exe",
    [string]$Out = (Join-Path $env:TEMP "lienzo-godot-check"),
    [switch]$NoRender,
    [switch]$LienzoShots
)
$ErrorActionPreference = "Stop"
$app = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$proj = Join-Path $Out "project"
if (-not (Test-Path $Godot)) { Write-Error "Godot not found: $Godot (use -Godot <path to Godot.exe>)" }
if (Test-Path $proj) { Remove-Item -Recurse -Force $proj }
New-Item -ItemType Directory -Force $proj | Out-Null

function Invoke-Logged([string]$exe, [string[]]$arguments, [string]$log, [string]$workdir) {
    $err = "$log.err"
    $p = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $workdir -NoNewWindow -Wait -PassThru `
        -RedirectStandardOutput $log -RedirectStandardError $err
    Add-Content -Path $log -Value (Get-Content -Raw -Path $err -ErrorAction SilentlyContinue)
    Remove-Item $err -ErrorAction SilentlyContinue
    return $p.ExitCode
}

# Errors that matter: parse / load / script errors. Godot's own leak report when a --script run quits is noise.
function Get-Problems([string]$log) {
    Get-Content $log | Where-Object {
        ($_ -match 'SCRIPT ERROR|Parse Error|ERROR:|LIENZO-CHECK FAIL|Failed loading|Cannot open|Failed to load') -and
        ($_ -notmatch 'leaked at exit|RID allocations|ObjectDB instances|were leaked')
    }
}

Write-Host "1/4 exporting the designs into $proj"
$env:LIENZO_GODOT_PROJECT = $proj
Push-Location $app
try {
    $code = Invoke-Logged "cargo" @("test", "--quiet", "godot_check_export", "--", "--ignored", "--exact", "export::godot::tests::godot_check_export") (Join-Path $Out "export.log") $app
} finally { Pop-Location }
if ($code -ne 0) { Get-Content (Join-Path $Out "export.log") | Select-Object -Last 40; Write-Error "the export failed (see $Out\export.log)" }
Copy-Item (Join-Path $PSScriptRoot "check.gd"), (Join-Path $PSScriptRoot "render.gd") $proj
$scenes = (Get-Content (Join-Path $proj "lienzo_check.txt")).Count
Write-Host "    $scenes scenes"

Write-Host "2/4 importing the assets"
$importLog = Join-Path $Out "import.log"
Invoke-Logged $Godot @("--headless", "--path", "`"$proj`"", "--import") $importLog $proj | Out-Null

Write-Host "3/4 loading every scene (headless)"
$checkLog = Join-Path $Out "check.log"
$code = Invoke-Logged $Godot @("--headless", "--path", "`"$proj`"", "--script", "res://check.gd") $checkLog $proj
$problems = @(Get-Problems $importLog) + @(Get-Problems $checkLog)
Get-Content $checkLog | Where-Object { $_ -match 'LIENZO-CHECK' } | ForEach-Object { Write-Host "    $_" }
if ($code -ne 0 -or $problems.Count -gt 0) {
    $problems | Select-Object -First 60 | ForEach-Object { Write-Host "    $_" -ForegroundColor Red }
    Write-Error "the Godot check failed (exit $code, $($problems.Count) error lines; see $importLog and $checkLog)"
}

if (-not $NoRender) {
    Write-Host "4/4 rendering the scenes to PNG"
    $shots = Join-Path $Out "godot"
    $renderLog = Join-Path $Out "render.log"
    $code = Invoke-Logged $Godot @("--path", "`"$proj`"", "--script", "res://render.gd", "--", "`"$shots`"") $renderLog $proj
    $code2 = Invoke-Logged $Godot @("--path", "`"$proj`"", "--script", "res://render.gd", "--", "`"$shots`"", "template", "portrait") "$renderLog.portrait" $proj
    $problems = @(Get-Problems $renderLog) + @(Get-Problems "$renderLog.portrait")
    if ($code -ne 0 -or $code2 -ne 0 -or $problems.Count -gt 0) {
        $problems | Select-Object -First 30 | ForEach-Object { Write-Host "    $_" -ForegroundColor Red }
        Write-Error "rendering failed (see $renderLog)"
    }
    Write-Host "    $((Get-ChildItem $shots -Filter *.png).Count) images in $shots"
}

if ($LienzoShots) {
    $exe = Join-Path $app "target\release\lienzo-ui.exe"
    $dest = Join-Path $Out "lienzo"
    New-Item -ItemType Directory -Force $dest | Out-Null
    $n = (& $exe --templates | Measure-Object -Line).Lines
    for ($i = 0; $i -lt $n; $i++) {
        $png = Join-Path $dest ("template{0:D2}.png" -f $i)
        Start-Process -FilePath $exe -ArgumentList @("--template", "$i", "--no-tutorial", "--screenshot", "`"$png`"") -Wait -NoNewWindow | Out-Null
    }
    Write-Host "    Lienzo screenshots in $dest"
}
Write-Host "Godot check passed: $scenes scenes"
exit 0
