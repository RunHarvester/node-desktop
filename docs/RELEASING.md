# Releasing RunHarvester Node

The release runbook for every platform: desktop (this repository), Android
([node-mobile](https://github.com/RunHarvester/node-mobile)) and ESP32
([node-esp32](https://github.com/RunHarvester/node-esp32)). CI builds; people sign, review and publish.

What is signed where:

| What | Signed by | Where the key lives |
| --- | --- | --- |
| Update manifest (`manifest.json.sig`) | the maintainer, locally, with `rh-node-release` | offline only; never on a server, in a repository or in GitHub secrets |
| Windows binaries and NSIS installer | SignPath Foundation, from the release workflow | SignPath's HSM; GitHub holds only an API token |
| Microsoft Store package | Microsoft, on submission | Microsoft |
| Android app bundle | the maintainer with the upload key, then Google (Play App Signing) | upload key offline with the maintainer; app signing key at Google |
| macOS app | nobody (ad-hoc signature only, no Apple Developer ID) | none |
| ESP32 images | nobody beyond the manifest; a locked production board also needs the Secure Boot key | offline, see node-esp32 `docs/BUILDING.md` |

## Placeholders

Identifiers that do not exist yet appear in the repositories as placeholders. Replace them when they are issued.

| Placeholder | What it is | Where it is used | Where it comes from |
| --- | --- | --- | --- |
| `<STORE_PRODUCT_ID>` | Microsoft Store product ID (12 characters, `9N...`) | `README.md` (Store link, `winget install --source msstore`), the docs site page `node/install` | Partner Center, the app's **Product identity** |
| `STORE_IDENTITY_NAME` (repository variable), `{{STORE_IDENTITY_NAME}}` | `Package/Identity/Name` of the MSIX | `release.yml` passes it to `packaging/windows/msix/make-msix.ps1`, which fills `AppxManifest.xml` | Partner Center, **Product identity** |
| `STORE_PUBLISHER` (repository variable), `{{STORE_PUBLISHER}}` | `Package/Identity/Publisher`, `CN=...` | as above | Partner Center, **Product identity** |
| `{{VERSION}}` | MSIX version `x.y.z.0` | `AppxManifest.xml` | filled by `make-msix.ps1` |
| `<VERSION>`, `<SHA256>` | version and installer hash | `packaging/winget/*.yaml` | the published GitHub release and its `SHA256SUMS.txt` |
| `<RELEASE_DATE>` | date of the first public release | `CHANGELOG.md` of node-core, node-desktop, node-mobile, node-esp32 | the day `v0.1.1` is published |
| `SIGNPATH_API_TOKEN`, `SIGNPATH_ORGANIZATION_ID` (secrets) | SignPath access | `release.yml` | SignPath, after the Foundation accepts the project |
| board photo | `docs/images/board-photo-placeholder.svg` | node-esp32 `README.md` | a photo of a board running the firmware |

Already final, no placeholder: the winget package id `Isentro.RunHarvesterNode` and the Google Play URL
`https://play.google.com/store/apps/details?id=com.runharvester.node` (live once the app is published).

## One-time setup

### Release signing key (update manifest)

The public key is compiled into every app (`RELEASE_PUBLIC_KEY` in node-core's `crates/rh-node-update/src/manifest.rs`);
the private half is with the maintainer. Keep at least two offline copies. If a new key is ever needed:

```sh
cargo run --release -p rh-node-update --bin rh-node-release -- keygen ./release.key   # in a node-core checkout
```

It prints the public key and writes the private key (base64 ed25519 seed, mode `0600` on Unix; it refuses to overwrite a
file). Rotating: ship a build with the new public key in node-core, signed with the **old** key, and wait until nodes
run it; nodes that never updated trust only the old key.

### SignPath Foundation (Windows code signing)

1. Apply at [signpath.org](https://signpath.org) with this repository. The project must meet the Foundation's
   conditions: OSI license, public repository, release builds in CI from the public source,
   [code signing policy](CODE_SIGNING_POLICY.md) linked from the README, multi-factor authentication for the team.
2. In SignPath create the project `node-desktop` with:
   - signing policy `release-signing`, with manual approval by the maintainer;
   - artifact configuration `binaries`:

     ```xml
     <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
       <zip-file>
         <pe-file path="rh-node-app.exe"><authenticode-sign /></pe-file>
         <pe-file path="rh-node.exe"><authenticode-sign /></pe-file>
       </zip-file>
     </artifact-configuration>
     ```

   - artifact configuration `installer`:

     ```xml
     <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
       <zip-file>
         <pe-file path="RunHarvester-Node-*-windows-x86_64.exe"><authenticode-sign /></pe-file>
       </zip-file>
     </artifact-configuration>
     ```

   - GitHub.com as the trusted build system for the repository.
3. In GitHub, **Settings > Environments**, check the environment `release` (the organisation's `publish.ps1` creates it
   with a deployment rule that allows only tags `v*`), and add the secrets `SIGNPATH_API_TOKEN` (a CI user with the submitter role) and
   `SIGNPATH_ORGANIZATION_ID` to that environment. Only the Windows job of `release.yml`, on a tag, can read them.

Until this is done, releases still build: the Windows files stay unsigned and the draft release says so.

### Microsoft Store

1. Register in [Partner Center](https://partner.microsoft.com/dashboard) as an individual developer (free) and reserve
   the name **RunHarvester Node**.
2. From **Product identity**, set the repository variables `STORE_IDENTITY_NAME` and `STORE_PUBLISHER`
   (**Settings > Secrets and variables > Actions > Variables**) and replace `<STORE_PRODUCT_ID>` in `README.md` and on
   the docs site.
3. Store listing: publisher display name `Isentró Kft.`, copyright `Copyright (C) 2026 Isentró Kft.`, a privacy policy
   URL, the source link `https://github.com/RunHarvester/node-desktop`. The package declares the restricted capability
   `runFullTrust` (a classic Win32 app): explain it in the submission as "desktop app packaged with the Desktop Bridge".

### Google Play

1. In [Play Console](https://play.google.com/console) create the app `com.runharvester.node` and enrol in **Play App
   Signing** (Google keeps the app signing key).
2. Create an upload key on your own machine and keep it offline; never add it to a repository or to GitHub secrets:

   ```sh
   keytool -genkeypair -v -keystore upload-keystore.jks -alias upload -keyalg RSA -keysize 4096 -validity 10000
   keytool -export -rfc -keystore upload-keystore.jks -alias upload -file upload_certificate.pem
   ```

   Register `upload_certificate.pem` as the upload key in Play Console.
3. Store listing: developer name, copyright `Copyright (C) 2026 Isentró Kft.`, privacy policy, the data safety form,
   and the foreground service declaration (`specialUse`: the app keeps the owner's node connected while sharing is on).

### winget

After the first **signed** NSIS release, submit the manifests from `packaging/winget/` to
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) (see "Windows" below). Later versions can be
submitted the same way or with `wingetcreate update Isentro.RunHarvesterNode`.

### GitHub organisation

`node-github/scripts/publish.ps1` and `set-org.ps1` apply the repository and organisation settings (branch rules,
secret scanning, private vulnerability reporting, Dependabot, Actions defaults). Requiring two-factor authentication
for the organisation is a manual setting: **Organization settings > Authentication security**.

## Release checklist

For a version `X.Y.Z`:

1. **node-core first**, if it changed: merge, tag `vX.Y.Z` in node-core, then move the git tag of node-core in the
   `Cargo.toml` files of the apps (pull requests in each repository, with the regenerated `Cargo.lock`).
2. **Versions.** node-desktop: `[workspace.package] version` in `Cargo.toml`. node-mobile: `version` in `pubspec.yaml`
   (`X.Y.Z+<build number>`, the build number always increases) and `rust/Cargo.toml`. node-esp32: `version` in
   `app/Cargo.toml` (the firmware compares it with the manifest; it must equal the release version it is listed under,
   or the board installs the same image again).
3. **Changelog.** Move "Unreleased" to `## [X.Y.Z] - YYYY-MM-DD` and add the compare links.
4. **Tag** from `main` (signed if you have a signing key set up for git):

   ```sh
   git tag -s vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

   The tag starts `.github/workflows/release.yml` of that repository. It refuses a tag that does not match the
   version in the manifest files, and a build that enables a development feature.
5. **Review the draft release**: the files, `SHA256SUMS.txt`, the notes. Approve the SignPath requests (desktop).
6. **Publish** the GitHub releases. Artifacts of a draft release cannot be downloaded by nodes, so publish before the
   manifest goes live.
7. **Manifest**: add the artifacts, sign, upload (see below).
8. **Stores**: upload the MSIX to Partner Center, the signed app bundle to Play, the winget manifests to winget-pkgs.

## Windows

`release.yml`, job `windows` (GitHub-hosted Windows runner, environment `release`):

1. `cargo build --release --locked -p rh-node-app -p rh-node`.
2. With SignPath configured: the binaries go to SignPath (`binaries`), come back signed, and replace the unsigned ones.
3. `makensis` builds `RunHarvester-Node-X.Y.Z-windows-x86_64.exe` (per-user, publisher `Isentró Kft.`).
4. With SignPath configured: the installer goes to SignPath (`installer`) and comes back signed. Without it the
   workflow warns, and the draft release notes say that the Windows files are unsigned.
5. With the Store variables set: `make-msix.ps1` builds the Store package without self-update; it is attached to the
   workflow run as `store-msix-for-partner-center`, not to the release.

Microsoft Store: download the MSIX from the workflow run, upload it in Partner Center as a new submission. The Store
signs it and updates installed copies itself.

winget: copy `packaging/winget/*.yaml` to `manifests/i/Isentro/RunHarvesterNode/X.Y.Z/` of a winget-pkgs fork, replace
`<VERSION>` in all three files and `<SHA256>` with the hash of the signed installer from `SHA256SUMS.txt`, check with
`winget validate --manifest <folder>` and `winget install --manifest <folder>`, and open a pull request.

## macOS

`release.yml`, job `macos`: `packaging/macos/build-app.sh` builds the universal bundle, `codesign --sign -` gives it an
ad-hoc signature, and `make-update-zip.sh` and `make-dmg.sh` pack it with `RH_NODE_MACOS_UNSIGNED=1`. The release notes
tell users how to remove the quarantine flag (README, "macOS: unsigned, not notarized"). A failed macOS job does not
block the Windows and Linux files; the draft says the macOS build is missing.

## Linux

`release.yml`, job `linux` (Ubuntu 22.04, so the AppImage runs on older glibc): `packaging/linux/build-appimage.sh` with
a pinned, checksum-verified `appimagetool`, and `packaging/linux/build-cli-tarball.sh`. The release gets the AppImage,
the CLI tarball for people and the bare `rh-node-X.Y.Z-linux-x86_64` binary for the updater.

The static CLI builds for routers (`scripts/build-cli-targets.ps1`) are not part of the workflow; attach them by hand if
a release should carry them (`gh release upload vX.Y.Z <files>`), and add their manifest keys.

## Android

`release.yml` of node-mobile builds `flutter build appbundle --release`, removes the debug signature that the Gradle
build applies, and attaches `runharvester-node-X.Y.Z.aab` (unsigned) to a draft release. Then, on your machine:

```sh
gh release download vX.Y.Z -R RunHarvester/node-mobile -p "*.aab"
jarsigner -keystore upload-keystore.jks -sigalg SHA256withRSA -digestalg SHA-256 \
  -signedjar runharvester-node-X.Y.Z-upload.aab runharvester-node-X.Y.Z.aab upload
jarsigner -verify runharvester-node-X.Y.Z-upload.aab
```

Upload the signed bundle to the internal testing track in Play Console, check it on a device, then promote it. Play
re-signs it with the app signing key. Installed apps learn about the update through Play In-App Updates; there is no
other update path, so Android artifacts never go into the update manifest.

## ESP32

`release.yml` of node-esp32 installs the ESP toolchain, builds the board firmware with the product feature set, refuses
a build that contains `dev-insecure`, `qemu` or `ota-test-key`, and attaches to a draft release:

- `rh-esp32s3-X.Y.Z-full.bin`: bootloader, partition table and application, flashed at `0x0` by people;
- `rh-esp32s3-X.Y.Z.bin`: the application image that boards install over the air;
- `SHA256SUMS.txt`.

The OTA image goes into the update manifest under the artifact key `esp32s3-tdisplay` (see below). Locked production
boards need `app-signed.bin` from `scripts/build_production.ps1` instead, signed with the Secure Boot key on the
maintainer's machine; those images are never built in CI.

## Sign and publish the update manifest

The manifest at `https://runharvester.com/node/releases/manifest.json` lists the artifacts of the current releases
with their SHA-256. Nodes verify its signature before reading it, so only the holder of the release key can publish.

```sh
# in node-desktop, after the GitHub releases are published
gh release download vX.Y.Z -R RunHarvester/node-desktop -D release
curl -fsSLO https://runharvester.com/node/releases/manifest.json          # the current one, kept with --previous

python3 packaging/make-manifest.py --version X.Y.Z --min-supported 0.1.0 --rollout 10 \
  --base-url https://github.com/RunHarvester/node-desktop/releases/download/vX.Y.Z \
  --notes-url https://github.com/RunHarvester/node-desktop/releases/tag/vX.Y.Z \
  --artifact windows-x86_64=release/RunHarvester-Node-X.Y.Z-windows-x86_64.exe \
  --artifact linux-x86_64-appimage=release/RunHarvester_Node-X.Y.Z-x86_64.AppImage \
  --artifact linux-x86_64-cli=release/rh-node-X.Y.Z-linux-x86_64 \
  --artifact macos-universal=release/RunHarvester-Node-X.Y.Z-macos-universal.zip \
  --previous manifest.json --out manifest.json

rh-node-release sign manifest.json --key-file <offline key file>     # or RH_NODE_RELEASE_KEY in the environment
rh-node-release verify manifest.json
```

- `--rollout` is the share of nodes that install `latest` (bucket: the first 8 bytes of `sha256(node_id)` mod 100).
  Raise it later by editing `rollout_percent` and signing again; the artifacts stay unchanged.
- `--min-supported` forces every older node to install at once, regardless of its setting and open sessions. Keep it in
  step with the gateway's minimum version.
- Rollback means publishing a newer version built from the good commit; nodes never install a lower version.
- `"available": false` stops all installs (kill switch) until a corrected manifest is signed.
- `expires_at` is 30 days ahead by default (`--expires-in-days`). After it, nodes refuse the manifest, so a stale copy
  served by a cache cannot hold them on an old release. Re-make (with `--previous`) and re-sign it well before then,
  even when nothing else changed; `rh-node-release sign` refuses an already expired manifest.
- `sign` refuses a manifest the app would reject and writes `manifest.json.sig` (base64 ed25519 over the exact bytes).
  Do not reformat `manifest.json` after signing.

Upload `manifest.json.sig` first, then `manifest.json`, to `https://runharvester.com/node/releases/` (the website's
deployment, not part of these repositories). A node that fetches the pair in between sees a bad signature, keeps its
version and tries again later. Serve the manifest with a short cache lifetime (for example `Cache-Control: max-age=300`).

## Known issues

- **Autostart of the Store build.** The app registers "launch at login" under
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. A packaged (MSIX) app most likely cannot start that way; it needs
  a `windows.startupTask` extension in `AppxManifest.xml` and the matching `StartupTask` API in the app. Until then,
  test autostart of the Store build before each submission and say in the listing if it does not work.
- **One base URL per manifest release.** `make-manifest.py` builds every artifact URL from one `--base-url`. An ESP32
  image listed under the same version as the desktop files must be reachable under that URL too: attach it to the
  node-desktop release as well (`gh release upload vX.Y.Z rh-esp32s3-X.Y.Z.bin -R RunHarvester/node-desktop`) before
  running `make-manifest.py` with `--artifact esp32s3-tdisplay=...`.
- **macOS** builds are unsigned, not notarized and not yet tested on a real Mac.
- **Android** release builds are signed with the debug key by the Gradle build; the workflow strips that signature, and
  the upload key signs locally. A local `flutter build appbundle` is not uploadable as is.
