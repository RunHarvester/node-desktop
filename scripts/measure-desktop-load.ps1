<#
  Load of rh-node-app per scenario: idle, drag (window moved ~60 times a second), resize, minimized.
  Reports app CPU (% of one core), app 3D GPU %, dwm.exe CPU and 3D GPU % (Acrylic is composed by DWM),
  root renders per second (trace target rh_node_app::frames), working set / private bytes.
  Usage: measure-desktop-load.ps1 -Exe <path> -Material glass|opaque -Seconds 15
#>
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('glass', 'opaque')][string]$Material = 'glass',
    [int]$Seconds = 15,
    [switch]$Dark,
    [switch]$Wide,
    [string]$LogFilter = 'rh_node_app::frames=trace'
)
$ErrorActionPreference = 'Stop'

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class W {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
'@

function Get-Gpu([int]$ProcessId) {
    try {
        $samples = (Get-Counter "\GPU Engine(pid_${ProcessId}_*engtype_3D)\Utilization Percentage" -ErrorAction Stop).CounterSamples
        ($samples | Measure-Object CookedValue -Sum).Sum
    } catch { 0 }
}

$data = Join-Path ([IO.Path]::GetTempPath()) ("rh-node-load-" + [guid]::NewGuid().ToString('N'))
$log = Join-Path $data 'stdout.log'
New-Item -ItemType Directory -Force $data | Out-Null
'{"refresh_token":"x"}' | Set-Content -NoNewline (Join-Path $data 'secrets.json')
$(if ($Wide) { '{"node_enabled":false,"onboarding_done":true,"close_hint_shown":true,"details_open":true}' } else { '{"node_enabled":false,"onboarding_done":true,"close_hint_shown":true}' }) | Set-Content (Join-Path $data 'desktop.json')

$env:RH_NODE_DATA_DIR = $data
$env:RH_NODE_SECRET_STORE = 'file'
$env:RH_NODE_API_URL = 'http://127.0.0.1:9'
$env:RUST_LOG = $LogFilter
$env:RH_NODE_MATERIAL = $Material
$env:RH_NODE_THEME = $(if ($Dark) { 'dark' } else { 'light' })

$p = Start-Process -FilePath $Exe -PassThru -RedirectStandardOutput $log
$dwm = Get-Process dwm | Select-Object -First 1
try {
    Start-Sleep 6
    $p.Refresh(); $h = $p.MainWindowHandle
    if ($h -eq 0) { throw 'no window' }
    [void][W]::SetForegroundWindow($h)
    $r = New-Object W+RECT; [void][W]::GetWindowRect($h, [ref]$r)
    $w0 = $r.R - $r.L; $h0 = $r.B - $r.T

    $frames = { if (Test-Path $log) { @(Select-String -Path $log -Pattern 'rh_node_app::frames' -SimpleMatch).Count } else { 0 } }

    $results = @()
    foreach ($scenario in 'idle', 'drag', 'resize', 'minimized') {
        if ($scenario -eq 'minimized') { [void][W]::ShowWindow($h, 6); Start-Sleep 2 }
        $p.Refresh(); $dwm.Refresh()
        $f0 = & $frames; $c0 = $p.TotalProcessorTime; $d0 = $dwm.TotalProcessorTime
        $gpuApp = @(); $gpuDwm = @()
        $clock = [Diagnostics.Stopwatch]::StartNew(); $i = 0; $nextSample = 0
        while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
            $t = $clock.Elapsed.TotalSeconds
            if ($scenario -eq 'drag') {
                $x = $r.L + [int](200 * [Math]::Sin($i / 20.0)); $y = $r.T + [int](120 * [Math]::Cos($i / 20.0))
                [void][W]::SetWindowPos($h, [IntPtr]::Zero, $x, $y, 0, 0, 0x0015)  # NOSIZE|NOZORDER|NOACTIVATE
                $i++; Start-Sleep -Milliseconds 16
            } elseif ($scenario -eq 'resize') {
                $dw = [int](150 * [Math]::Sin($i / 25.0))
                [void][W]::SetWindowPos($h, [IntPtr]::Zero, $r.L, $r.T, $w0 + 150 + $dw, $h0, 0x0014)  # NOZORDER|NOACTIVATE
                $i++; Start-Sleep -Milliseconds 16
            } else { Start-Sleep -Milliseconds 250 }
            if ($t -ge $nextSample) { $gpuApp += Get-Gpu $p.Id; $gpuDwm += Get-Gpu $dwm.Id; $nextSample = $t + 1 }
        }
        $el = $clock.Elapsed.TotalSeconds
        $p.Refresh(); $dwm.Refresh()
        $results += [pscustomobject]@{
            scenario = $scenario
            'app CPU %' = '{0:N2}' -f (100 * ($p.TotalProcessorTime - $c0).TotalSeconds / $el)
            'app GPU %' = '{0:N2}' -f (($gpuApp | Measure-Object -Average).Average)
            'dwm CPU %' = '{0:N2}' -f (100 * ($dwm.TotalProcessorTime - $d0).TotalSeconds / $el)
            'dwm GPU %' = '{0:N2}' -f (($gpuDwm | Measure-Object -Average).Average)
            'renders/s' = '{0:N1}' -f (((& $frames) - $f0) / $el)
            'WS MB' = '{0:N1}' -f ($p.WorkingSet64 / 1MB)
            'private MB' = '{0:N1}' -f ($p.PrivateMemorySize64 / 1MB)
        }
        if ($scenario -ne 'minimized') { [void][W]::SetWindowPos($h, [IntPtr]::Zero, $r.L, $r.T, $w0, $h0, 0x0014); Start-Sleep 2 }
    }
    "material=$Material exe=$((Get-Item $Exe).Length / 1MB -as [int]) MB"
    $results | Format-Table -AutoSize | Out-String -Width 200
}
finally {
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
    Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
}

