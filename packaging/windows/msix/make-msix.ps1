<#
.SYNOPSIS
  Builds the Microsoft Store package (MSIX) of the desktop app.

.DESCRIPTION
  Builds rh-node-app with `--no-default-features --features store` into target\store (the Store updates the app, so
  this build has no self-update and says so in its menu), stages it with logos made from assets\runharvester-node.png
  and the filled-in AppxManifest.xml, and packs it with makeappx from the Windows SDK.

  Output: target\packaging\RunHarvester-Node-<version>-windows-x86_64.msix, unsigned: the Store signs it on
  submission. To install it locally first, sign it with a certificate whose subject equals -Publisher.

.PARAMETER IdentityName
  Package identity name from Partner Center (Product identity). Default: env RH_NODE_STORE_IDENTITY_NAME.

.PARAMETER Publisher
  Package publisher from Partner Center, e.g. `CN=...`. Default: env RH_NODE_STORE_PUBLISHER.

.PARAMETER Version
  x.y.z of the app; default: the workspace version in Cargo.toml. The package gets x.y.z.0 (the Store reserves the
  fourth part).

.PARAMETER MakeAppx
  Path to makeappx.exe. Default: env RH_NODE_MAKEAPPX, then PATH, then the newest Windows 10/11 SDK.

.EXAMPLE
  packaging\windows\msix\make-msix.ps1 -IdentityName <STORE_IDENTITY_NAME> -Publisher 'CN=<STORE_PUBLISHER_ID>'
#>
param(
    [string]$IdentityName = $env:RH_NODE_STORE_IDENTITY_NAME,
    [string]$Publisher = $env:RH_NODE_STORE_PUBLISHER,
    [string]$Version,
    [string]$MakeAppx = $env:RH_NODE_MAKEAPPX
)

$ErrorActionPreference = 'Stop'

if (-not $IdentityName -or -not $Publisher) {
    throw 'pass -IdentityName and -Publisher (or set RH_NODE_STORE_IDENTITY_NAME and RH_NODE_STORE_PUBLISHER)'
}

$root = Resolve-Path (Join-Path $PSScriptRoot '..\..\..')

if (-not $Version) {
    $Version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
}

if (-not $MakeAppx) {
    $onPath = Get-Command makeappx.exe -ErrorAction SilentlyContinue
    $MakeAppx = if ($onPath) {
        $onPath.Source
    } else {
        Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue |
            Where-Object { $_.Directory.Parent.Name -as [version] } |
            Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
}

if (-not $MakeAppx) { throw 'makeappx.exe not found: install the Windows SDK, put it on PATH or set RH_NODE_MAKEAPPX' }

# Its own target directory, so the self-updating release build in target\release stays as it is.
$targetDir = Join-Path $root 'target\store'

Push-Location $root
try {
    cargo build --release -p rh-node-app --no-default-features --features store --target-dir $targetDir
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}
finally {
    Pop-Location
}

$stage = Join-Path $root 'target\msix'
$assets = Join-Path $stage 'Assets'

Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $assets | Out-Null
Copy-Item (Join-Path $targetDir 'release\rh-node-app.exe') $stage

# The logo sizes the manifest names, scaled from the 512 px app icon.
Add-Type -AssemblyName System.Drawing
$icon = [System.Drawing.Image]::FromFile((Join-Path $root 'assets\runharvester-node.png'))
try {
    foreach ($logo in @(
            @{ Name = 'Square44x44Logo.png'; Size = 44 },
            @{ Name = 'Square150x150Logo.png'; Size = 150 },
            @{ Name = 'StoreLogo.png'; Size = 50 })) {
        $bitmap = New-Object System.Drawing.Bitmap $logo.Size, $logo.Size
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.DrawImage($icon, 0, 0, $logo.Size, $logo.Size)
            $bitmap.Save((Join-Path $assets $logo.Name), [System.Drawing.Imaging.ImageFormat]::Png)
        }
        finally {
            $graphics.Dispose()
            $bitmap.Dispose()
        }
    }
}
finally {
    $icon.Dispose()
}

$manifest = Get-Content -Raw -Encoding utf8 (Join-Path $PSScriptRoot 'AppxManifest.xml')
$manifest = $manifest.Replace('{{STORE_IDENTITY_NAME}}', [System.Security.SecurityElement]::Escape($IdentityName))
$manifest = $manifest.Replace('{{STORE_PUBLISHER}}', [System.Security.SecurityElement]::Escape($Publisher))
$manifest = $manifest.Replace('{{VERSION}}', "$Version.0")

if ($manifest -match '\{\{\w+\}\}') { throw "unfilled placeholder $($Matches[0]) in AppxManifest.xml" }

[IO.File]::WriteAllText((Join-Path $stage 'AppxManifest.xml'), $manifest, (New-Object System.Text.UTF8Encoding $false))

$out = Join-Path $root 'target\packaging'
$package = Join-Path $out "RunHarvester-Node-$Version-windows-x86_64.msix"

New-Item -ItemType Directory -Force $out | Out-Null
& $MakeAppx pack /o /d $stage /p $package
if ($LASTEXITCODE -ne 0) { throw 'makeappx pack failed' }

Write-Host "   $package"
