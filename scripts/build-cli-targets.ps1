<#
.SYNOPSIS
  Builds the minimal static `rh-node` (no keychain, no D-Bus) for the Linux musl targets and OpenWrt MIPS from a
  Windows host, and the Windows arm64 CLI.

.DESCRIPTION
  Linux musl: cargo-zigbuild, Zig as the C compiler and linker. MIPS (tier 3): the same plus nightly Rust with
  `-Zbuild-std` and rust-src, as a static non-PIE executable (Zig's static-pie for MIPS crashes at start).
  Windows arm64: `cargo xwin cache xwin` downloads Microsoft's CRT and SDK into -XwinCache and accepts their licence;
  rust-lld links against it. The C and assembly of `ring` is built
  by Zig through the two small executables of scripts/zig-shim.c (cargo-xwin itself wants clang-cl, which is not
  installed). Environment variables are set for this run only.

  Output: target/packaging/rh-node-<version>-<manifest key>, the file name the updater downloads (Windows arm64:
  rh-node-<version>-windows-aarch64-cli.exe, the bare executable: the manifest key `windows-aarch64` is an NSIS
  installer, a packaging step this script does not do).
  See docs/BUILDING.md ("Minimal static builds"). macOS is not built here (it needs a Mac); Android is `flutter build apk`.

.PARAMETER Targets
  Rust target triples; default all of them.

.PARAMETER Profile
  Cargo profile: `min-size` (default, the static builds) or `release`. Windows arm64 always uses `release`.

.PARAMETER ZigDir
  Folder with zig.exe, used when `zig` is not on PATH. Default: env RH_NODE_ZIG_DIR.

.PARAMETER XwinCache
  Where cargo-xwin keeps Microsoft's CRT and SDK. Default: env XWIN_CACHE_DIR, otherwise cargo-xwin's own default
  (%LOCALAPPDATA%\cargo-xwin).
#>
param(
    [string[]]$Targets = @(
        'x86_64-unknown-linux-musl',
        'aarch64-unknown-linux-musl',
        'armv7-unknown-linux-musleabihf',
        'arm-unknown-linux-musleabihf',
        'mips-unknown-linux-musl',
        'mipsel-unknown-linux-musl',
        'aarch64-pc-windows-msvc'
    ),
    [ValidateSet('release', 'min-size')]
    [string]$Profile = 'min-size',
    [string]$ZigDir = $env:RH_NODE_ZIG_DIR,
    [string]$XwinCache = $(if ($env:XWIN_CACHE_DIR) { $env:XWIN_CACHE_DIR } else { Join-Path $env:LOCALAPPDATA 'cargo-xwin' })
)

$ErrorActionPreference = 'Stop'

# Target triple -> manifest key (Platform::key in rh-node-update).
$keys = @{
    'x86_64-unknown-linux-musl'      = 'linux-x86_64-min-cli'
    'aarch64-unknown-linux-musl'     = 'linux-aarch64-cli'
    'armv7-unknown-linux-musleabihf' = 'linux-armv7hf-cli'
    'arm-unknown-linux-musleabihf'   = 'linux-armv6hf-cli'
    'mips-unknown-linux-musl'        = 'linux-mips-cli'
    'mipsel-unknown-linux-musl'      = 'linux-mipsel-cli'
    'aarch64-pc-windows-msvc'        = 'windows-aarch64'
}
$tierThree = @('mips-unknown-linux-musl', 'mipsel-unknown-linux-musl')
$unitSeparator = [char]0x1f

# Environment overrides of one build; restored in `finally` so the caller's session is left as it was.
$saved = @{}
function Set-BuildEnv([string]$Name, [string]$Value) {
    if (-not $saved.ContainsKey($Name)) { $saved[$Name] = [Environment]::GetEnvironmentVariable($Name, 'Process') }
    [Environment]::SetEnvironmentVariable($Name, $Value, 'Process')
}

# cc-rs runs one executable, so `zig cc ...` becomes zcc.exe and `zig lib` becomes llvm-lib.exe (the archiver of MSVC targets).
function Build-ZigShims([string]$Dir) {
    New-Item -ItemType Directory -Force $Dir | Out-Null
    $source = Join-Path $PSScriptRoot 'zig-shim.c'
    $cc = '-DPRE="-target aarch64-windows-gnu -O2 -fno-sanitize=undefined -fno-stack-protector"'
    if (-not (Test-Path (Join-Path $Dir 'zcc.exe'))) { zig cc -O2 '-DSUB="cc"' $cc $source -o (Join-Path $Dir 'zcc.exe') }
    if (-not (Test-Path (Join-Path $Dir 'llvm-lib.exe'))) { zig cc -O2 '-DSUB="lib"' $source -o (Join-Path $Dir 'llvm-lib.exe') }
    Remove-Item (Join-Path $Dir '*.pdb') -ErrorAction SilentlyContinue
}

$root = Split-Path -Parent $PSScriptRoot

if (-not (Get-Command zig -ErrorAction SilentlyContinue)) {
    if (-not $ZigDir -or -not (Test-Path (Join-Path $ZigDir 'zig.exe'))) {
        throw 'zig not found: put it on PATH, set RH_NODE_ZIG_DIR or pass -ZigDir'
    }
    Set-BuildEnv 'Path' "$ZigDir;$env:Path"
}

if (-not (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue)) { throw 'cargo-zigbuild is missing: cargo install cargo-zigbuild --locked' }

$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$out = Join-Path $root 'target\packaging'

New-Item -ItemType Directory -Force $out | Out-Null
Push-Location $root

try {
    $installed = rustup target list --installed

    foreach ($target in $Targets) {
        if (-not $keys.ContainsKey($target)) { throw "unknown target $target; known: $($keys.Keys -join ', ')" }

        Write-Host "== $target"
        $suffix = ''
        Set-BuildEnv 'CARGO_ENCODED_RUSTFLAGS' $null

        if ($target -in $tierThree) {
            # No prebuilt std for tier 3: nightly builds it from rust-src. Quoted: PowerShell splits on the comma.
            Set-BuildEnv 'CARGO_ENCODED_RUSTFLAGS' '-Crelocation-model=static'
            cargo +nightly zigbuild '-Zbuild-std=std,panic_unwind' --profile $Profile -p rh-node --no-default-features --target $target
            $built = Join-Path $root "target\$target\$Profile\rh-node"
        }
        elseif ($target -eq 'aarch64-pc-windows-msvc') {
            if (-not (Get-Command cargo-xwin -ErrorAction SilentlyContinue)) { throw 'cargo-xwin is missing: cargo install cargo-xwin --locked' }
            $xwin = Join-Path $XwinCache 'xwin'
            if (-not (Test-Path (Join-Path $xwin 'crt\lib\aarch64\msvcrt.lib'))) {
                Set-BuildEnv 'XWIN_CACHE_DIR' $XwinCache
                cargo xwin cache xwin --xwin-arch aarch64
            }
            $shims = Join-Path $root 'target\zig-shim'
            Build-ZigShims $shims
            Set-BuildEnv 'CRATE_CC_NO_DEFAULTS' '1'
            Set-BuildEnv 'CC_aarch64_pc_windows_msvc' (Join-Path $shims 'zcc.exe')
            Set-BuildEnv 'AR_aarch64_pc_windows_msvc' (Join-Path $shims 'llvm-lib.exe')
            Set-BuildEnv 'CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER' 'rust-lld'
            Set-BuildEnv 'CARGO_ENCODED_RUSTFLAGS' ((
                "-Lnative=$xwin/crt/lib/aarch64",
                "-Lnative=$xwin/sdk/lib/um/aarch64",
                "-Lnative=$xwin/sdk/lib/ucrt/aarch64") -join $unitSeparator)
            cargo build --release -p rh-node --target $target
            $built = Join-Path $root "target\$target\release\rh-node.exe"
            $suffix = '-cli.exe'
        }
        else {
            if ($installed -notcontains $target) { throw "rustup target missing: rustup target add $target" }
            cargo zigbuild --profile $Profile -p rh-node --no-default-features --target $target
            $built = Join-Path $root "target\$target\$Profile\rh-node"
        }

        if ($LASTEXITCODE -ne 0) { throw "build failed for $target" }

        $artifact = Join-Path $out "rh-node-$version-$($keys[$target])$suffix"
        Copy-Item $built $artifact -Force
        Write-Host ("   {0}  {1:N2} MiB" -f $artifact, ((Get-Item $artifact).Length / 1MB))
    }
}
finally {
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
    Pop-Location
}
