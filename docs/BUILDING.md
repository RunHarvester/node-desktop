# Building RunHarvester Node from source

Everything builds from the workspace root with Cargo. How release artifacts and installers are made, signed and
published is in [RELEASING.md](RELEASING.md); this page covers building and running from source.

## Prerequisites

| Platform | Install |
| --- | --- |
| All | Rust stable (`rustup`, edition 2024) with `rustfmt` and `clippy`, Git |
| Windows | Visual Studio Build Tools with the "Desktop development with C++" workload (MSVC and the Windows SDK; `rc.exe` embeds the icon) |
| Linux, CLI only | `sudo apt install build-essential pkg-config libdbus-1-dev` (not needed for the [minimal static build](#minimal-static-builds-routers-and-boards)) |
| Linux, desktop app | the CLI packages plus `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libvulkan-dev libfontconfig-dev libfreetype-dev libssl-dev libgtk-3-dev libayatana-appindicator3-dev` |
| macOS, desktop app | macOS 11 or later, Xcode command line tools (`xcode-select --install`); the scripts add the `aarch64-apple-darwin` and `x86_64-apple-darwin` targets |

The crates of [node-core](https://github.com/RunHarvester/node-core) come from its git tag (see `Cargo.toml`); Cargo
fetches them on the first build. To build against a local checkout of node-core instead, see
[CONTRIBUTING.md](../CONTRIBUTING.md#working-on-core-and-the-app-together).

## What to build

| Artifact | Command | Output |
| --- | --- | --- |
| Desktop app | `cargo build --release -p rh-node-app` | `target/release/rh-node-app(.exe)` |
| Desktop app, Microsoft Store build | `cargo build --release -p rh-node-app --no-default-features --features store` | the same binary without self-update |
| CLI / headless node | `cargo build --release -p rh-node` | `target/release/rh-node(.exe)` |
| Everything, debug | `cargo build --workspace` | debug builds of both crates |

The Store build must use `--no-default-features`: the default `self-update` feature would otherwise stay on and bring
the self-updater into the binary. `packaging/windows/msix/make-msix.ps1` builds it that way.

The release profile is `lto = "fat"`, `codegen-units = 1`, the default `opt-level = 3` (relay speed over size),
`strip = true`, and never `panic = "abort"` (a panicking task must not take the node down). A cold release build of the
app and the CLI takes several minutes; `rh-node-app.exe` is about 15 MiB and `rh-node.exe` about 7 MiB.

The Windows build embeds `assets/runharvester-node.ico` into the executable; the fonts in
`crates/rh-node-app/assets/fonts` are compiled into the binary, so it runs without extra files.

## Run from source

Desktop app against production:

```sh
cargo run --release -p rh-node-app
```

Against a local API and website (plain `http://` is allowed only for loopback addresses):

```sh
RH_NODE_API_URL=http://127.0.0.1:3000 RH_NODE_SITE_URL=http://127.0.0.1:5173 cargo run --release -p rh-node-app
```

PowerShell:

```powershell
$env:RH_NODE_API_URL = "http://127.0.0.1:3000"; $env:RH_NODE_SITE_URL = "http://127.0.0.1:5173"
cargo run --release -p rh-node-app
```

Useful while developing:

| Variable | Effect |
| --- | --- |
| `RH_NODE_DATA_DIR` | separate settings and counters, e.g. a throw-away test profile |
| `RH_NODE_SECRET_STORE=file` | keep secrets in an owner-only file instead of the OS keychain |
| `RH_NODE_THEME=light` / `dark` | force the app theme (default: follow the system) |
| `RH_NODE_MATERIAL=glass` / `opaque` | force the window material (see [DESIGN.md](DESIGN.md#materials)) |
| `RH_NODE_DEBUG_OVERLAY=1` | frame and memory overlay in the corner of the window (see [DESKTOP.md](DESKTOP.md)) |
| `RUST_LOG=debug` | verbose logs; target hosts are never logged |

The CLI is described in [CLI.md](CLI.md) and [HEADLESS.md](HEADLESS.md).

## Tests and checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p rh-node-app --no-default-features --features store
```

Performance budgets of the window (renders, CPU, memory) are measured from outside the app on Windows:
`scripts/measure-desktop-idle.ps1` and `scripts/measure-desktop-load.ps1` (see [DESIGN.md](DESIGN.md#budget)).

## Minimal static builds (routers and boards)

`rh-node` has a cargo feature `keychain` (on by default). With `--no-default-features` the OS keychain code and its
D-Bus dependency are not compiled at all: the binary is fully static (musl), keeps the refresh token and the device key
in the owner-only file `secrets.json` (mode `0600`) and signs in with `rh-node login --manual` (a code, no browser). On
Linux the battery check only reads `/sys/class/power_supply` and a metered network is never detected, so there are no
D-Bus calls either way.

From a Windows host, [scripts/build-cli-targets.ps1](../scripts/build-cli-targets.ps1) builds all of the targets below
and writes `target/packaging/rh-node-<version>-<manifest key>`, the name the updater downloads (Windows arm64 is the
bare `rh-node-<version>-windows-aarch64-cli.exe`; the manifest key `windows-aarch64` is an installer, which this
script does not produce). It sets its environment variables for the run only:

```powershell
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf arm-unknown-linux-musleabihf aarch64-pc-windows-msvc
rustup toolchain install nightly --profile minimal --component rust-src   # MIPS only (tier 3, -Zbuild-std)
cargo install cargo-zigbuild cargo-xwin --locked                          # and Zig 0.17+ (see below)
scripts\build-cli-targets.ps1                                             # all; -Targets <triple,...> for a subset
```

| Variable | Meaning |
| --- | --- |
| `RH_NODE_ZIG_DIR` | directory with `zig.exe`, when Zig is not on `PATH` |
| `XWIN_CACHE_DIR` | where `cargo xwin` keeps Microsoft's CRT and SDK for the Windows arm64 build (about 1.1 GB; downloading it accepts the Microsoft license) |

The `min-size` profile is `release` with `opt-level = "s"`; `panic = "abort"` stays off, and `opt-level = "z"` is not
used because relay speed matters more than the last few hundred kilobytes. The Windows arm64 build uses the plain
`release` profile.

| Target | Manifest key | Platform |
| --- | --- | --- |
| `x86_64-unknown-linux-musl` | `linux-x86_64-min-cli` | Linux x86_64 without keychain |
| `aarch64-unknown-linux-musl` | `linux-aarch64-cli` | Linux ARM64 |
| `armv7-unknown-linux-musleabihf` | `linux-armv7hf-cli` | Linux ARMv7 hard-float (OpenWrt ARM, set-top boxes) |
| `arm-unknown-linux-musleabihf` | `linux-armv6hf-cli` | Linux ARMv6 hard-float (Raspberry Pi Zero/1) |
| `mips-unknown-linux-musl` | `linux-mips-cli` | OpenWrt MIPS big-endian |
| `mipsel-unknown-linux-musl` | `linux-mipsel-cli` | OpenWrt mipsel |
| `aarch64-pc-windows-msvc` | (`windows-aarch64`, installer not built) | Windows ARM64 |

The key `linux-x86_64-cli` stays the glibc build with the keychain: a node that updated itself from the keychain build
to a build without it would lose its refresh token and device key, so the two never share a key. Soft-float ARM has
no key, and the updater leaves such a build alone.

Measured sizes (stripped) and memory at `--help`:

| Key | Binary | `--help` max RSS |
| --- | --- | --- |
| `linux-x86_64-min-cli` | 4.13 MiB | 3.6 MB native |
| `linux-aarch64-cli` | 3.76 MiB | 16.5 MB under qemu |
| `linux-armv7hf-cli` | 3.61 MiB | 14.1 MB under qemu |
| `linux-armv6hf-cli` | 3.66 MiB | 30.9 MB under qemu (`-cpu arm1176`) |
| `linux-mips-cli` | 4.55 MiB | 11.9 MB under qemu-mips |
| `linux-mipsel-cli` | 4.55 MiB | 11.8 MB under qemu-mipsel |
| Windows arm64 (`release`) | 5.26 MiB | not run (no ARM64 Windows machine; the PE header says ARM64) |

The RSS under qemu includes the emulator itself, so those numbers are an upper bound. The ARM builds fit a router with
4 MB of flash; the MIPS builds do not yet, so a 4 MB MIPS router needs a smaller build than this repository produces
today.

How the awkward targets are built:

- **MIPS.** `-Zbuild-std=std,panic_unwind` on nightly (no prebuilt std for tier 3) and `-C relocation-model=static`:
  Zig's default static-PIE for MIPS crashes at start under qemu, the static non-PIE binary runs. MIPS32 has no 64-bit
  atomics in `std`, so the byte counters of `rh-node-core` use `portable-atomic`. Not PIE means no ASLR for the image
  (stack, heap and mmap are still randomised if the kernel does it).
- **Windows arm64.** `cargo xwin` downloads Microsoft's CRT and SDK and `rust-lld` links against them. The C and
  assembly of `ring` are compiled by Zig: [scripts/zig-shim.c](../scripts/zig-shim.c) is built into `zcc.exe`
  (`zig cc -target aarch64-windows-gnu`) and `llvm-lib.exe` (`zig lib`) under `target/zig-shim`, because cc-rs runs a
  single executable. The Visual Studio ARM64 build tools are not needed.

Smoke test of an ARM build on Linux or WSL without root (the qemu `.deb` is only unpacked):

```sh
apt download qemu-user-static && dpkg -x qemu-user-static_*.deb ~/qemu-user-static/root
~/qemu-user-static/root/usr/bin/qemu-aarch64-static ./rh-node-0.1.1-linux-aarch64-cli --version
```

## macOS

There is no Apple Developer account behind this project, so official macOS builds are **unsigned and not notarized**
(they carry only an ad-hoc signature). The release workflow builds them on GitHub's macOS runners; they have not yet
been tested on a real Mac, so expect rough edges and please report them.

Order of the scripts (on a Mac, from the workspace root; each takes an optional version, default the workspace one):

| Step | Script | Needs | Output in `target/packaging/` |
| --- | --- | --- | --- |
| 1 | `packaging/macos/build-app.sh` | Rust, Xcode command line tools | universal `RunHarvester Node.app` (`lipo` of arm64 and x86_64, macOS 11+, `.icns` from `assets/runharvester-node.png`) |
| 2 (optional) | `packaging/macos/sign.sh` | a Developer ID in `APPLE_SIGNING_IDENTITY` | the same bundle, signed with the hardened runtime and `packaging/macos/entitlements.plist` |
| 3 (optional) | `packaging/macos/notarize.sh` | a notarytool profile in `APPLE_NOTARY_PROFILE` | the same bundle, notarized and stapled |
| 4 | `packaging/macos/make-update-zip.sh` | the bundle | `RunHarvester-Node-<v>-macos-universal.zip`, the updater artifact (manifest key `macos-universal`) |
| 5 | `packaging/macos/make-dmg.sh` | the bundle | `RunHarvester-Node-<v>-macos-universal.dmg` for manual downloads |

Steps 4 and 5 insist on a stapled bundle unless `RH_NODE_MACOS_UNSIGNED=1` is set, which is how the release workflow
packs the unsigned build. Steps 2 and 3 exist for anyone who has a Developer ID; `APPLE_TEAM_ID` is used once, to
create the notarytool profile. An unsigned build also runs locally with `cargo run --release -p rh-node-app`.

What is written but unverified on real hardware: the `cfg(target_os = "macos")` code (battery through
`IOPSGetTimeRemainingEstimate`, the `ditto -x -k` and `open -n` calls of the updater), the plists, the scripts and the
template menu-bar icons `assets/runharvester-node-template.png` (18 px) and `@2x` (36 px). The decisions behind the
updater (path checks, bundle swap) are plain functions with unit tests that run on any OS.

Power limits on macOS: on battery **is** detected; a metered network **is not** (it always reads "not metered"), so the
"pause on a metered connection" limit never fires there.

## Continuous integration

GitHub Actions run on every pull request and on `main` (`.github/workflows/ci.yml`): formatting, clippy and tests on
Linux and Windows, and a check of the Store build. Tags `v*` run `.github/workflows/release.yml`, which builds every
installer and package and publishes them as a draft GitHub release; see [RELEASING.md](RELEASING.md).
