# RunHarvester Node for desktop

[![CI](https://github.com/RunHarvester/node-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/RunHarvester/node-desktop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/RunHarvester/node-desktop)](https://github.com/RunHarvester/node-desktop/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

Use your own computer as an exit for your RunHarvester jobs. RunHarvester Node runs quietly in the tray (or as a
headless service), opens one outbound encrypted tunnel to RunHarvester, and lets your jobs, and the accounts you share
it with, reach websites through your connection, within the limits you set.

<p align="center">
  <img src="docs/images/desktop-sign-in.png" alt="RunHarvester Node on Windows: the first-run screen with the route RunHarvester, this computer, websites" width="300">
</p>

- **No open ports, no admin rights.** The node dials out; it installs and runs as your user.
- **Web traffic only.** Other accounts' connections are limited to TCP 80/443 and UDP 443 on public addresses. Your
  local network, the loopback and the machine itself are never reachable for them.
- **You set the limits.** Speed, daily and monthly volume, a weekly schedule, pause on battery or on a metered
  connection. Pause or stop at any time from the tray.
- **Nothing about the sites is kept.** The node does not log or show which hosts it carried, only volumes.
- **Signed updates.** Every update is checked against an ed25519 signature and a SHA-256 before it is installed.

## Install

| Platform | How | Updates |
| --- | --- | --- |
| Windows 10/11 | [Microsoft Store](https://apps.microsoft.com/detail/<STORE_PRODUCT_ID>), or `winget install --id <STORE_PRODUCT_ID> --source msstore` | by the Store |
| Windows 10/11 | `winget install --id Isentro.RunHarvesterNode --source winget`, or the installer `RunHarvester-Node-<version>-windows-x86_64.exe` from [Releases](https://github.com/RunHarvester/node-desktop/releases/latest) | by the app (signed manifest) |
| macOS 11+ | `RunHarvester-Node-<version>-macos-universal.dmg` from [Releases](https://github.com/RunHarvester/node-desktop/releases/latest); **unsigned, not notarized**, see below | by the app |
| Linux x86_64 | `RunHarvester_Node-<version>-x86_64.AppImage` from [Releases](https://github.com/RunHarvester/node-desktop/releases/latest) | by the app |
| Linux servers, Raspberry Pi | the `rh-node` CLI: `rh-node-<version>-linux-x86_64.tar.gz` from [Releases](https://github.com/RunHarvester/node-desktop/releases/latest), other CPUs from source; see [docs/HEADLESS.md](docs/HEADLESS.md) | by the CLI |

Every release lists `SHA256SUMS.txt`; check a manual download with `sha256sum -c SHA256SUMS.txt --ignore-missing`
(or `Get-FileHash` on Windows). The Windows installer is signed through the SignPath Foundation programme
([code signing policy](docs/CODE_SIGNING_POLICY.md)); a release whose installer could not be signed says so in its
notes.

After installing, open the app, choose **Sign in with browser**, approve the device on the RunHarvester website, and
switch sharing on. On a machine without a browser run `rh-node login --manual` (see [docs/CLI.md](docs/CLI.md)).

### macOS: unsigned, not notarized

The project has no Apple Developer account, so macOS will refuse to open the app the first time ("cannot be opened
because the developer cannot be verified" or "is damaged"). If you trust the release (compare its SHA-256 with
`SHA256SUMS.txt`), drag the app to Applications and remove the quarantine flag:

```sh
xattr -dr com.apple.quarantine "/Applications/RunHarvester Node.app"
```

Or build it yourself from source (see [docs/BUILDING.md](docs/BUILDING.md#macos)). The macOS build has not yet been
tested on real hardware; reports are very welcome.

## FAQ

**Can I install both the Microsoft Store version and the installer from GitHub?**
Do not: pick one. Both would start at login and try to run the same node, and only one copy can share at a time. If you
switch, uninstall the other first (Settings > Apps) and sign in again in the new one.

**What does the node send to RunHarvester?**
Its version, platform, a device name and public key at registration, and the tunnel itself. The bytes of proxied
connections pass through; the node does not inspect, store or report which sites they go to.

**Does it slow down my internet?**
Only as much as you allow. The upload limit defaults to 20 Mbit/s; set speed and volume limits and a schedule in
**Limits**, or let it pause on battery and on metered connections.

**How do I stop it?**
Turn sharing off in the window or the tray, or quit the app. *Sign out* in the menu also revokes the sign-in on the
server and deletes the device key from this computer.

**Where are the logs?**
Run the app or `rh-node run` with `RUST_LOG=debug` to see them in the terminal. They never contain target hosts.

More answers: [docs.runharvester.com/node](https://docs.runharvester.com/node).

## Build from source

```sh
git clone https://github.com/RunHarvester/node-desktop
cd node-desktop
cargo run --release -p rh-node-app      # desktop app
cargo run --release -p rh-node -- --help  # CLI
```

Linux needs the GTK, X11/Wayland and appindicator development packages; Windows needs the MSVC build tools. The full
list, the Store build, the static router builds and macOS packaging are in [docs/BUILDING.md](docs/BUILDING.md).

## Architecture

| Path | What |
| --- | --- |
| `crates/rh-node-app` | the desktop app: a GPUI window and tray icon over `rh-node-core`; the `store` feature makes the Microsoft Store build |
| `crates/rh-node` | `rh-node`, the headless CLI and service |
| `packaging/` | NSIS installer, MSIX package, winget manifests, AppImage, CLI tarball, macOS bundle and disk image, release manifest tool |
| `scripts/` | cross-builds of the CLI for routers, performance measurements of the window |
| `third_party/xattr` | a patched copy of a dependency of GPUI |

The node logic (sign-in, tunnel, limits, updates) lives in [node-core](https://github.com/RunHarvester/node-core); this
repository is the shell around it. How the tunnel and the updates work is described in node-core's
[architecture document](https://github.com/RunHarvester/node-core/blob/main/docs/ARCHITECTURE.md).

Documentation in this repository:

- [docs/DESKTOP.md](docs/DESKTOP.md): behaviour of the desktop app, tray, autostart, macOS notes
- [docs/CLI.md](docs/CLI.md) and [docs/HEADLESS.md](docs/HEADLESS.md): the `rh-node` CLI, systemd user service
- [docs/BUILDING.md](docs/BUILDING.md): building, static builds, macOS
- [docs/DESIGN.md](docs/DESIGN.md): visual design and performance budget
- [docs/RELEASING.md](docs/RELEASING.md): release process for every platform
- [docs/CODE_SIGNING_POLICY.md](docs/CODE_SIGNING_POLICY.md): who signs Windows releases and how

## Related repositories

| Repository | What |
| --- | --- |
| [node-core](https://github.com/RunHarvester/node-core) | shared core: protocol, node runtime, updater |
| [node-mobile](https://github.com/RunHarvester/node-mobile) | Android app |
| [node-esp32](https://github.com/RunHarvester/node-esp32) | firmware for ESP32-S3 boards |
| [Documentation](https://docs.runharvester.com/node) | installation, updates, security and privacy, FAQ |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) (commits need a DCO sign-off) and the [Code of Conduct](CODE_OF_CONDUCT.md).
Rules for working in this codebase, for people and coding agents alike, are in [AGENTS.md](AGENTS.md). Report
security problems privately as described in [SECURITY.md](SECURITY.md).

## License

Copyright (C) 2026 Isentró Kft. Licensed under [GPL-3.0-or-later](LICENSE); see [NOTICE](NOTICE) for third-party
material.

"RunHarvester", the logo and the app icons are trademarks of Isentró Kft. and are not covered by the GPL
([TRADEMARKS.md](TRADEMARKS.md), [assets/LICENSE-BRAND](assets/LICENSE-BRAND)). Forks must use their own name and icons.
