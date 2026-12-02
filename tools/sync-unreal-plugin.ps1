<#
  Refreshes app/unreal-plugin/UICanvas (the UI Canvas Unreal Engine plugin that Lienzo UI embeds and installs into
  Unreal projects) from its canonical source folder. Build output (Binaries, Intermediate, Saved) and dot-files are
  never copied; files that no longer exist in the source are removed from the copy (the copy is a mirror).

    powershell -NoProfile -File tools/sync-unreal-plugin.ps1
    powershell -NoProfile -File tools/sync-unreal-plugin.ps1 -Source "D:\path\to\Plugins\UICanvas"

  Afterwards `cargo build` embeds the new copy (build.rs lists every file of app/unreal-plugin/UICanvas).
  Remember to bump Version / VersionName in UICanvas.uplugin when the plugin changes: Lienzo UI only updates a
  project's copy of the plugin when the embedded one is newer.
#>
param(
    [string]$Source = (Join-Path $env:USERPROFILE 'Documents\Herramientas para Unity\Herramientas para Unity\Unreal\Plugins\UICanvas')
)
$ErrorActionPreference = 'Stop'
$app = Split-Path -Parent $PSScriptRoot
$dest = Join-Path $app 'unreal-plugin\UICanvas'

if (-not (Test-Path -LiteralPath (Join-Path $Source 'UICanvas.uplugin'))) {
    Write-Host "No UICanvas.uplugin in $Source (pass -Source <plugin folder>)."
    exit 2
}
New-Item -ItemType Directory -Force -Path $dest | Out-Null

# /MIR mirrors the tree; /XD and /XF keep build output and dot-files out of the copy.
$log = robocopy $Source $dest /MIR /XD Binaries Intermediate Saved .vs .git /XF '.*' /NJH /NJS /NP /NDL /R:1 /W:1
$code = $LASTEXITCODE
$log | Where-Object { $_.Trim() } | ForEach-Object { Write-Host $_.Trim() }
if ($code -ge 8) {
    Write-Host "[sync-unreal-plugin] robocopy failed ($code)."
    exit $code
}
$uplugin = Get-Content -Raw -LiteralPath (Join-Path $dest 'UICanvas.uplugin') | ConvertFrom-Json
$count = (Get-ChildItem -LiteralPath $dest -Recurse -File).Count
Write-Host "[sync-unreal-plugin] OK: UICanvas $($uplugin.VersionName) (Version $($uplugin.Version)), $count files in $dest"
exit 0
