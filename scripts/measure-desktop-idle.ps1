<#
.SYNOPSIS
    Measures what the desktop app costs while it sits idle, against its idle budget.

.DESCRIPTION
    Starts the built app with a throw-away data directory (signed in, node stopped, no network), lets it settle,
    then watches it for -Seconds: average CPU, working set growth and the number of root renders, which the app logs
    as one `rh_node_app::frames` trace line each (RUST_LOG=rh_node_app::frames=trace).

    Budget, window open and untouched with the node stopped:
      - average CPU <= 1 % of one core (stricter than Task Manager, which divides by the core count)
      - 0 renders
      - working set growth <= 5 MB (the real limit is per 60 minutes: run with -Seconds 3600 for that one)
    With -Minimized the window is minimized first and the budget is 0 renders.

    Exit code: 0 within budget, 1 over budget, 2 could not run the measurement.

.EXAMPLE
    scripts\measure-desktop-idle.ps1 -Seconds 60
    scripts\measure-desktop-idle.ps1 -Seconds 60 -Minimized
#>
param(
    [int]$Seconds = 60,
    [int]$SettleSeconds = 6,
    [switch]$Minimized,
    [string]$Exe,
    [double]$MaxCpuPercent = 1.0,
    [double]$MaxGrowthMb = 5.0
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

function Stop-Measurement([string]$Message) {
    [Console]::Error.WriteLine($Message)
    exit 2
}

if (-not $Exe) {
    $Exe = @('release', 'debug') | ForEach-Object { Join-Path $repo "target\$_\rh-node-app.exe" } |
        Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $Exe -or -not (Test-Path $Exe)) {
    Stop-Measurement 'rh-node-app.exe not found: build it first (cargo build -p rh-node-app --release) or pass -Exe'
}

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Idle {
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
}
'@

$data = Join-Path ([IO.Path]::GetTempPath()) ("rh-node-idle-" + [guid]::NewGuid().ToString('N'))
$log = Join-Path $data 'stdout.log'
New-Item -ItemType Directory -Force $data | Out-Null
'{"refresh_token":"idle-measurement"}' | Set-Content -NoNewline (Join-Path $data 'secrets.json')
'{"node_enabled":false,"onboarding_done":true,"close_hint_shown":true}' | Set-Content (Join-Path $data 'desktop.json')

# The child inherits this environment; nothing here is set for the caller's session afterwards.
$saved = @{}
$environment = @{
    RH_NODE_DATA_DIR = $data
    RH_NODE_SECRET_STORE = 'file'
    RH_NODE_API_URL = 'http://127.0.0.1:9'
    RUST_LOG = 'rh_node_app::frames=trace'
}
foreach ($name in $environment.Keys) {
    $saved[$name] = [Environment]::GetEnvironmentVariable($name)
    [Environment]::SetEnvironmentVariable($name, $environment[$name])
}

$process = $null
try {
    $process = Start-Process -FilePath $Exe -PassThru -RedirectStandardOutput $log
    Start-Sleep -Seconds $SettleSeconds
    $process.Refresh()

    if ($process.HasExited) {
        Stop-Measurement "the app exited during start-up (code $($process.ExitCode))"
    }
    if ($Minimized) {
        if ($process.MainWindowHandle -eq 0) {
            Stop-Measurement 'the app has no window to minimize'
        }
        [void][Idle]::ShowWindow($process.MainWindowHandle, 6)
        Start-Sleep -Seconds 2
    }

    $framePattern = 'rh_node_app::frames'
    $countFrames = {
        if (Test-Path $log) {
            @(Select-String -Path $log -Pattern $framePattern -SimpleMatch -ErrorAction SilentlyContinue).Count
        } else { 0 }
    }

    $process.Refresh()
    $framesBefore = & $countFrames
    $cpuBefore = $process.TotalProcessorTime
    $memoryBefore = $process.WorkingSet64
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $peak = $memoryBefore

    while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
        Start-Sleep -Seconds ([Math]::Min(5, [Math]::Max(1, $Seconds - [int]$clock.Elapsed.TotalSeconds)))
        $process.Refresh()
        if ($process.HasExited) {
            Stop-Measurement 'the app exited while it was being measured'
        }
        $peak = [Math]::Max($peak, $process.WorkingSet64)
    }

    $process.Refresh()
    $elapsed = $clock.Elapsed.TotalSeconds
    $cpuPercent = 100.0 * ($process.TotalProcessorTime - $cpuBefore).TotalSeconds / $elapsed
    $growthMb = ($process.WorkingSet64 - $memoryBefore) / 1MB
    $renders = (& $countFrames) - $framesBefore

    $failures = @()
    if ($renders -gt 0) { $failures += "$renders renders (budget 0)" }
    if (-not $Minimized) {
        if ($cpuPercent -gt $MaxCpuPercent) { $failures += ('CPU {0:N2} % (budget {1} %)' -f $cpuPercent, $MaxCpuPercent) }
        if ($growthMb -gt $MaxGrowthMb) { $failures += ('working set +{0:N1} MB (budget {1} MB)' -f $growthMb, $MaxGrowthMb) }
    }

    '{0}: {1:N0} s, CPU {2:N2} % of one core, working set {3:N1} MB (+{4:N1} MB, peak {5:N1} MB), {6} renders' -f `
        $(if ($Minimized) { 'minimized' } else { 'open' }), $elapsed, $cpuPercent,
        ($process.WorkingSet64 / 1MB), $growthMb, ($peak / 1MB), $renders

    if ($failures.Count -gt 0) {
        'OVER BUDGET: ' + ($failures -join '; ')
        exit 1
    }
    'WITHIN BUDGET'
    exit 0
}
finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name]) }
    Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
}
