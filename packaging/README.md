# Packaging

Scripts and templates that turn the builds of this repository into installers and packages. Every artifact installs
per user, without admin rights. The release process that runs them (CI, code signing, the signed update manifest,
the stores) is described in [docs/RELEASING.md](../docs/RELEASING.md).

| Manifest key | File | Built by | Installed by the updater as |
| --- | --- | --- | --- |
| `windows-x86_64` | `RunHarvester-Node-<v>-windows-x86_64.exe` | `windows/installer.nsi` | silent run `/S`, then the old process exits |
| `linux-x86_64-appimage` | `RunHarvester_Node-<v>-x86_64.AppImage` | `linux/build-appimage.sh` | atomic replace of `$APPIMAGE`, then re-exec |
| `linux-x86_64-cli` | `rh-node-<v>-linux-x86_64` (bare binary) | `linux/build-cli-tarball.sh` | `self-replace` of `rh-node`, then re-exec |
| `macos-universal` | `RunHarvester-Node-<v>-macos-universal.zip` (`.app`) | `macos/*.sh` | `ditto -x -k` next to the bundle, rename swap, `open -n` |
| (none, the Store updates it) | `RunHarvester-Node-<v>-windows-x86_64.msix` | `windows/msix/make-msix.ps1` | Microsoft Store |

The Windows installer carries both `rh-node-app.exe` and `rh-node.exe`, so the headless CLI on Windows updates through
it too (without `/RELAUNCH`; restart `rh-node run` yourself or from your task scheduler). The tarball
`rh-node-<v>-linux-x86_64.tar.gz` and the macOS `.dmg` are for manual downloads only; the manifest points at the bare
binary and the zip.

| Path | What |
| --- | --- |
| `windows/installer.nsi` | per-user NSIS installer (`%LOCALAPPDATA%\Programs\RunHarvester Node`, uninstaller under HKCU, `/S` silent, `/RELAUNCH` starts the app after a silent install) |
| `windows/msix/` | `AppxManifest.xml` template and `make-msix.ps1` for the Microsoft Store |
| `winget/` | winget manifest templates for `Isentro.RunHarvesterNode` (the GitHub installer) |
| `linux/` | AppImage and CLI tarball scripts, the AppImage icon |
| `macos/` | app bundle, optional Developer ID signing and notarization, update zip, disk image |
| `make-manifest.py` | writes `manifest.json` for a release; `rh-node-release` signs it |
| `check-release-features.sh` | fails when a shipped build configuration enables `dev-insecure` |

Local builds, from the workspace root:

```sh
cargo build --release -p rh-node -p rh-node-app
makensis /DVERSION=0.2.0 /DDIST=..\..\target\release packaging\windows\installer.nsi   # Windows, NSIS 3 on PATH
packaging/linux/build-appimage.sh 0.2.0                                               # Linux, appimagetool on PATH
packaging/linux/build-cli-tarball.sh 0.2.0
```

Outputs land in `target/packaging/` (the NSIS output lands next to the script).

## Test an update locally

Serve a signed manifest and the artifacts from a local folder and point the CLI at it:

```sh
rh-node --update-manifest-url http://127.0.0.1:8000/manifest.json update check
```

(`RH_NODE_UPDATE_MANIFEST_URL` works too.) The signature must match the key compiled into that build.
