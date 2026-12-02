<#
  End-to-end check of the Unreal Engine export:
    1. creates a C++-free UE 5.8 project in a temporary folder (only a .uproject, no Source),
    2. exports the "Main menu" and "Pixel RPG HUD" templates into it through Lienzo UI's export
       (cargo test unreal_e2e_export -- --ignored), which also installs the embedded UI Canvas plugin,
    3. builds the editor target of that project (compiles Plugins/UICanvas) under the shared build lock,
    4. opens the editor headless and runs Deritu.UICanvas.AutoImport.* : ProjectDesigns waits for the plugin's
       startup auto-import and checks that every LienzoUI/Designs/*.json has an up-to-date DA_ and a compiled WBP_,
    5. checks the saved assets on disk.

    powershell -NoProfile -File tools/unreal-check/run.ps1            # temp project removed at the end
    powershell -NoProfile -File tools/unreal-check/run.ps1 -Keep      # keep it (path printed)

  Exit code 0 = everything passed. Logs are kept in <temp project>/../logs (printed on failure).
#>
param(
    [string]$Engine = 'C:\Program Files\Epic Games\UE_5.8',
    [switch]$Keep
)
$ErrorActionPreference = 'Stop'
$app = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$work = Join-Path ([IO.Path]::GetTempPath()) ("lienzo-unreal-check-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))
$project = Join-Path $work 'LienzoCheck'
$uproject = Join-Path $project 'LienzoCheck.uproject'
$logs = Join-Path $work 'logs'
New-Item -ItemType Directory -Force -Path $project, $logs | Out-Null
$failures = New-Object System.Collections.Generic.List[string]
function Fail([string]$m) { $failures.Add($m); Write-Host "[unreal-check] FAIL: $m" }

# 1. A blueprint-only project: no Modules, no Source. The plugin is NOT listed in Plugins: a project plugin with
#    "EnabledByDefault": true is enabled without editing the .uproject (this run proves it).
@'
{
	"FileVersion": 3,
	"EngineAssociation": "5.8",
	"Category": "",
	"Description": "Temporary project of the Lienzo UI end-to-end check."
}
'@ | Set-Content -LiteralPath $uproject -Encoding ASCII
Write-Host "[unreal-check] Project: $uproject"

# 2. Export through Lienzo UI.
Write-Host "[unreal-check] Exporting the templates with Lienzo UI..."
$env:LIENZO_UNREAL_E2E = $project
Push-Location $app
# cargo writes its progress to stderr: in Windows PowerShell that must not stop the script
$ErrorActionPreference = 'Continue'
try {
    $out = & cargo test unreal_e2e_export -- --ignored --nocapture 2>&1 | ForEach-Object { "$_" }
    $cargoCode = $LASTEXITCODE
} finally { Pop-Location; Remove-Item Env:\LIENZO_UNREAL_E2E -ErrorAction SilentlyContinue; $ErrorActionPreference = 'Stop' }
$out | Out-File -LiteralPath (Join-Path $logs 'export.log') -Encoding UTF8
$out | Where-Object { "$_" -match '^(new|update|same) |\[Lienzo UI\]|test result' } | ForEach-Object { Write-Host "  $_" }
if ($cargoCode -ne 0) { Fail "the export failed (cargo exit $cargoCode)"; }
$designs = @(Get-ChildItem -LiteralPath (Join-Path $project 'LienzoUI\Designs') -Filter *.json -ErrorAction SilentlyContinue)
if ($designs.Count -lt 2) { Fail "expected 2 designs in LienzoUI/Designs, found $($designs.Count)" }
if (-not (Test-Path -LiteralPath (Join-Path $project 'Plugins\UICanvas\UICanvas.uplugin'))) { Fail 'the UI Canvas plugin was not installed' }
if ((Get-Content -Raw -LiteralPath $uproject) -match 'UICanvas') { Fail 'the .uproject was edited' }

if ($failures.Count -eq 0) {
    # 3. Build the editor target of the project (UBT compiles the project's code plugins), under the shared lock.
    $mutex = New-Object System.Threading.Mutex($false, 'Global\HerramientasUnrealPluginBuild')
    Write-Host "[unreal-check] Waiting for the build lock..."
    try { [void]$mutex.WaitOne() } catch [System.Threading.AbandonedMutexException] { }
    try {
        Write-Host "[unreal-check] Building the editor target (Plugins/UICanvas)..."
        $buildLog = Join-Path $logs 'build.log'
        $bat = Join-Path $Engine 'Engine\Build\BatchFiles\Build.bat'
        $p = Start-Process -FilePath $bat -NoNewWindow -PassThru -Wait `
            -ArgumentList @('UnrealEditor', 'Win64', 'Development', "`"-Project=$uproject`"", '-WaitMutex', '-NoHotReload') `
            -RedirectStandardOutput $buildLog -RedirectStandardError "$buildLog.err"
        $buildCode = $p.ExitCode
    }
    finally { $mutex.ReleaseMutex(); $mutex.Dispose() }
    Get-Content -LiteralPath $buildLog | Where-Object { $_ -match '(error|warning) C\d+|: error|Result:' } | Select-Object -Unique -First 40 | ForEach-Object { Write-Host "  $_" }
    if ($buildCode -ne 0) { Fail "the editor build failed ($buildCode), log: $buildLog" }
}

if ($failures.Count -eq 0) {
    # 4. Headless editor: the startup auto-import runs, then the automation tests check its result.
    Write-Host "[unreal-check] Running Deritu.UICanvas.AutoImport in the editor..."
    $testLog = Join-Path $logs 'tests.log'
    $editor = Join-Path $Engine 'Engine\Binaries\Win64\UnrealEditor-Cmd.exe'
    $editorArgs = @("`"$uproject`"", '-ExecCmds="Automation RunTests Deritu.UICanvas.AutoImport;Quit"', '-unattended', '-nopause', '-nosplash',
        '-NullRHI', '-NoSound', '-stdout', '-FullStdOutLogOutput', "-abslog=`"$testLog`"")
    $null = Start-Process -FilePath $editor -NoNewWindow -PassThru -Wait -ArgumentList $editorArgs `
        -RedirectStandardOutput "$testLog.out" -RedirectStandardError "$testLog.err"
    $lines = Get-Content -LiteralPath $testLog
    $lines | Where-Object { $_ -match 'Lienzo UI auto-import:|Lienzo UI designs verified|Test Completed\. Result=' } |
        ForEach-Object { Write-Host ("  " + ($_ -replace '^\[[^\]]+\]\[[^\]]+\]', '')) }
    $done = @($lines | Where-Object { $_ -match 'Test Completed\. Result=' })
    $passed = @($done | Where-Object { $_ -match 'Result=\{Success\}' }).Count
    if ($done.Count -lt 3 -or $passed -ne $done.Count) { Fail "automation tests: $passed of $($done.Count) passed (expected 3), log: $testLog" }
    $verified = $lines | Where-Object { $_ -match 'Lienzo UI designs verified: \d+ of \d+' } | Select-Object -Last 1
    if (-not ($verified -match 'verified: (\d+) of (\d+)') -or $Matches[1] -ne $Matches[2] -or [int]$Matches[2] -ne $designs.Count) { Fail "not every design was verified ($verified)" }
    if (-not ($lines | Where-Object { $_ -match 'Lienzo UI auto-import: .*\(new\)' })) { Fail 'the startup auto-import did not import the designs' }
    $lines | Where-Object { $_ -match 'LogUICanvas: (Warning|Error)' } | Select-Object -Unique -First 20 | ForEach-Object { Write-Host ("  " + ($_ -replace '^\[[^\]]+\]\[[^\]]+\]', '')) }

    # 5. The assets on disk, one WBP_ and one DA_ per design.
    foreach ($d in $designs) {
        $cls = (Get-Content -Raw -LiteralPath $d.FullName | ConvertFrom-Json).canvas.className
        foreach ($asset in @("Widgets\WBP_$cls.uasset", "Designs\DA_$cls.uasset")) {
            $f = Join-Path $project "Content\UICanvas\$asset"
            if (Test-Path -LiteralPath $f) { Write-Host "  asset OK: Content\UICanvas\$asset" } else { Fail "missing $f" }
        }
    }
}

if ($failures.Count -eq 0) {
    Write-Host "[unreal-check] OK: $($designs.Count) designs exported, plugin built, auto-imported and verified in UE 5.8."
    if ($Keep) { Write-Host "[unreal-check] Kept: $work" } else { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
    exit 0
}
Write-Host "[unreal-check] FAILED ($($failures.Count)). Files kept in $work"
exit 1
