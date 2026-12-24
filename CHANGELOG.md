# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3] - 2026-12-24

### Fixed

- "Check now" tries again at once after an update failed to install; it did nothing for an hour.

### Security

- node-core 0.1.3: stricter address policy (only `2000::/3` is public IPv6; the node refuses its own addresses and its
  own IPv6 network), and stalled or half-closed streams no longer hold a slot. See its
  [changelog](https://github.com/RunHarvester/node-core/blob/v0.1.3/CHANGELOG.md).

## [0.1.2] - 2026-12-07

### Changed

- Updated dependencies: windows 0.101, anyhow 1.0.105, auto-launch 0.6.1, clap 4.6.10, and node-core's async-tungstenite 0.35 and ed25519-dalek 3.

## [0.1.1] - 2026-12-07

First public release.

### Added

- Desktop app for Windows, macOS and Linux: sign-in in the browser, start and stop sharing, the route RunHarvester →
  this computer → websites, the exit address and country websites see, today's traffic, activity chart, access list,
  limits (speed, daily and monthly volume, weekly schedule, pause on battery and on metered connections), tray icon,
  launch at login, light and dark themes, glass window material on Windows 11 and macOS.
- `rh-node` CLI for servers and terminals: `login` (with `--manual` for machines without a browser), `run`, `status`,
  `logout`, `limits`, `update`; a systemd user service example; static builds for Linux routers and boards.
- Microsoft Store build (`--features store`) without self-update; MSIX packaging script and winget manifests.
- Per-user NSIS installer (no admin rights) published by Isentró Kft., AppImage, CLI tarball, unsigned macOS app bundle
  and disk image.
- Signed self-updates for the installer, AppImage, CLI and macOS builds, with artifacts on GitHub Releases.

[Unreleased]: https://github.com/RunHarvester/node-desktop/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/RunHarvester/node-desktop/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/RunHarvester/node-desktop/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/RunHarvester/node-desktop/releases/tag/v0.1.1
