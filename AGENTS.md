# AGENTS.md

Working rules for this repository, for people and coding agents alike. Read it before the first change. When a rule
here and a habit disagree, the rule wins; when a rule blocks a sensible change, say so in the pull request instead of
working around it.

## What this repository is

The desktop app (`rh-node-app`, GPUI) and the headless CLI (`rh-node`) of RunHarvester Node for Windows, macOS and
Linux, plus everything that turns them into installers. The node logic is not here: it comes from
[node-core](https://github.com/RunHarvester/node-core) (`rh-node-core`, `rh-node-update`) through a git tag in
`Cargo.toml`. Fix node behaviour there; fix windows, tray, CLI and packaging here.

## Layout

| Path | What |
| --- | --- |
| `crates/rh-node-app/src/main.rs` | app start, single instance, tray, window |
| `crates/rh-node-app/src/ui/`, `view_model/` | screens and their state; `strings.rs` holds every user-visible string |
| `crates/rh-node-app/src/theme.rs`, `material.rs`, `icons.rs` | palette and radii tokens, window material, Lucide icons |
| `crates/rh-node-app/src/update_status.rs` | the only place the app talks to the updater; `STORE_BUILD` switches it off |
| `crates/rh-node-app/src/autostart.rs`, `single_instance.rs`, `tray.rs` | OS integration |
| `crates/rh-node/` | the CLI: `login`, `run`, `status`, `logout`, `limits`, `update` |
| `packaging/windows/` | NSIS installer (`installer.nsi`) and the Store package (`msix/`) |
| `packaging/winget/` | winget manifest templates (`Isentro.RunHarvesterNode`) |
| `packaging/linux/`, `packaging/macos/` | AppImage, CLI tarball, macOS bundle, zip and disk image |
| `packaging/make-manifest.py` | writes the release manifest that `rh-node-release` signs |
| `scripts/` | CLI cross-builds for routers, window performance measurements (PowerShell) |
| `third_party/xattr/` | patched dependency of GPUI; do not edit except to drop it |
| `docs/` | behaviour, CLI, building, design, releasing, code signing policy |

## Commands

Run from the repository root. All must pass before a commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p rh-node-app --no-default-features --features store
```

Linux needs the system packages listed in `docs/BUILDING.md`. For a change in node-core that the app needs, work
against a sibling checkout with an uncommitted `.cargo/config.toml` override (see `CONTRIBUTING.md`).

## Rules

### Builds and features

- `rh-node-app` has two shipped configurations: default (`self-update`, for the NSIS installer, AppImage and macOS) and
  `--no-default-features --features store` (Microsoft Store). The Store build must never contain the self-updater and
  must never offer "Check for updates"; keep `STORE_BUILD` the single switch, and check both configurations.
- `rh-node` has `keychain` (default) and `--no-default-features` (static musl build). A build without the keychain
  uses a different manifest key; never let one update into the other.
- No release configuration may enable `rh-tunnel-protocol/dev-insecure`. The release workflow fails if it does.
- Manifest keys, installer file names and the NSIS flags `/S` and `/RELAUNCH` are a contract with installed apps that
  update themselves. Do not rename them.

### Security and privacy

- Runs as the user: no admin rights, no system service, no inbound port. Do not add any.
- Never log, store or display target hosts of proxied connections; only volumes and counts.
- Secrets stay in `rh-node-core`'s secret store. Never print tokens or keys, never put them in errors or crash text.
- Do not change `RELEASE_PUBLIC_KEY` (it lives in node-core) and never commit a private key, a signing certificate, a
  Store identity or a SignPath token.
- Product addresses come from node-core's `config` module and its `RH_NODE_*` overrides; never hard-code another URL.

### Code

- Comments and doc comments are English and explain why: the platform quirk, the measurement, the trade-off. Do not
  narrate what the code does.
- No ticket, task or decision IDs anywhere: not in code, test names, comments, commit messages or docs. Name tests
  after the behaviour they prove.
- No personal or environment data: no absolute paths of a machine, user names, e-mail addresses, serial ports,
  internal hosts or IP addresses. Scripts take paths as parameters or environment variables with a clear error when
  they are missing.
- User-visible text lives in `strings.rs` and is plain English. Colours, radii and fonts come from `theme.rs` tokens,
  never from call sites. Read `docs/DESIGN.md` before changing anything visible, and keep its budget: an untouched
  window draws nothing.
- Keep dependencies few; a new one needs a reason in the pull request and a GPL-3.0-compatible license.
- Tests come with behaviour changes. Platform code that cannot run in CI gets its decisions extracted into plain
  functions with unit tests (see the macOS updater checks).

### Commits and pull requests

- [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/): `feat(app): …`, `fix(cli): …`,
  `build(packaging): …`, `docs: …`, `ci: …`. Scopes: `app`, `cli`, `tray`, `packaging`, `windows`, `macos`, `linux`.
- Every commit is signed off for the [DCO](https://developercertificate.org/): `git commit -s`.
- Turn on the repository hooks once per clone: `git config core.hooksPath .githooks`. The `commit-msg` hook rejects a
  subject that is not Conventional Commits or a message without a sign-off; CI checks the same and the pull request title.
- One logical change per pull request, with the commands you ran; screenshots for anything visible. User-visible
  changes go under "Unreleased" in `CHANGELOG.md`.

## What not to do

- Do not push to `main`, create tags or releases, or change repository settings; those are maintainer actions.
- Do not edit workflow permissions, add `pull_request_target`, or reference an action by tag instead of a full commit
  SHA. Signing secrets are only for `release.yml` jobs that run on tags.
- Do not commit build output (`target/`, `dist/`), logs, `Cargo.lock` changes unrelated to your change, or a local
  `.cargo/config.toml`.
- Do not reformat or reorganise code you are not otherwise changing.
