# Headless RunHarvester Node (`rh-node`)

`rh-node` runs a node without a window: on a Linux server, a Raspberry Pi, or from a Windows terminal. It uses the
same core as the desktop app and keeps the same rules: it dials out only (no open port), runs as your user (no root,
no system service), refuses private and local addresses after DNS resolution, and never prints the
sites it carries, only volumes.

## Linux

### 1. Install the binary

Download `rh-node-<version>-linux-x86_64.tar.gz` from the
[latest release](https://github.com/RunHarvester/node-desktop/releases/latest), check it against `SHA256SUMS.txt` of
the same release, and put the binary into your user's `~/.local/bin`:

```sh
sha256sum --ignore-missing -c SHA256SUMS.txt
tar -xzf rh-node-*-linux-x86_64.tar.gz
mkdir -p ~/.local/bin
install -m 0755 rh-node-*-linux-x86_64/rh-node ~/.local/bin/rh-node
rh-node --version
```

Other CPUs (ARM64, ARMv7, ARMv6, MIPS) and the static build without a keychain are built from source, see
[BUILDING.md](BUILDING.md#minimal-static-builds-routers-and-boards).

Building from source instead: `cargo build --release -p rh-node` (needs the `libdbus-1-dev` / `dbus-devel` package for
keychain support); the binary is `target/release/rh-node`.

### 2. Sign in

On a machine without a browser:

```sh
RH_NODE_SECRET_STORE=file rh-node login --manual
```

Open the printed link on any device, sign in, approve, and paste the code the page shows. This registers the machine
as a node with a device key generated locally.

### Where secrets are kept

The refresh token and the device key go to the OS keychain (Secret Service over D-Bus) when one answers. Headless
servers usually have none, and a systemd service may not see the keychain of your desktop session, so on servers use
`RH_NODE_SECRET_STORE=file` for **every** command, including the service below. Secrets then live in
`~/.local/share/runharvester-node/secrets.json`, created with permissions `0600` (readable by your user only). Without
the variable, `rh-node` uses the file automatically whenever no keychain answers.

The same directory holds `settings.json` (limits, node name) and today's counters. Override it with `--data-dir` or
`RH_NODE_DATA_DIR`.

### 3. Set limits (optional)

```sh
rh-node limits set --max-mbit 20 --daily-gb 5 --schedule "mon-fri 09:00-18:00" --schedule "sat,sun 10:00-22:00"
rh-node limits set --daily-gb off --clear-schedule
rh-node limits set --pause-on-battery false --pause-on-metered false
rh-node limits show
```

Speed applies to each direction; the daily cap counts both directions and resets at local midnight; schedule windows
use local time, and a window whose end is before its start runs past midnight. A running node applies changed limits
after a restart.

### 4. Run

Foreground, until Ctrl-C:

```sh
RH_NODE_SECRET_STORE=file rh-node run
```

`rh-node run` logs every state change (connecting, online, paused with its reason, retrying, ...). When the gateway is
unreachable it keeps retrying with growing, capped delays. It exits with code `3` when only you can fix the state:
signed out, access revoked on the website, or the node was started elsewhere. When the gateway requires a newer
version it installs the update instead (see Updates) and exits with `3` only where self-update is unavailable.

### 5. Start on boot with a systemd **user** unit

`~/.config/systemd/user/rh-node.service`:

```ini
[Unit]
Description=RunHarvester Node
Wants=network-online.target
After=network-online.target

[Service]
Environment=RH_NODE_SECRET_STORE=file
ExecStart=%h/.local/bin/rh-node run
Restart=on-failure
RestartSec=30
# Exit code 3 needs your action (sign in again, update); restarting would not help.
RestartPreventExitStatus=3

[Install]
WantedBy=default.target
```

```sh
systemctl --user daemon-reload
systemctl --user enable --now rh-node
loginctl enable-linger "$USER"   # keep user services running without an open login session
journalctl --user -u rh-node -f
```

### Status and sign-out

```sh
rh-node status    # sign-in, node id, secret store, today's volumes, limits
rh-node logout    # revokes the sign-in and wipes the refresh token and device key
```

### Updates

`rh-node run` checks the signed release manifest at start and every 6 hours. A newer release is downloaded in the
background, its signature and SHA-256 are verified, and it is installed once no session is open: the binary replaces
itself in place (no root) and re-execs with the same arguments. A release below the minimum supported version, or a
gateway refusal ("Update required"), installs at once. With `install_updates_automatically` set to `false` in
`settings.json`, `run` only logs that a version is available.

```sh
rh-node update check   # is there a newer release for this computer?
rh-node update apply   # install it now (then restart `rh-node run`)
```

Keep the binary in a directory your user can write (such as `~/.local/bin`), or self-update fails and the current
version keeps running. Releases never go down in version.

## Windows

Run from PowerShell or `cmd` as your normal user; no administrator rights are needed.

```powershell
rh-node.exe login          # opens the browser; sign in and approve
rh-node.exe limits set --daily-gb 10
rh-node.exe run            # Ctrl-C to stop
rh-node.exe status
rh-node.exe logout
rh-node.exe update apply   # runs the per-user installer silently; start `run` again afterwards
```

Secrets go to Windows Credential Manager (`runharvester-node`); settings and counters to
`%LOCALAPPDATA%\runharvester\runharvester-node\data`. "Pause on battery" uses the system power status, and "pause on
metered connection" follows the cost Windows reports for the internet connection.

## Platform notes

| Feature | Windows | Linux |
|---|---|---|
| Pause on battery | `GetSystemPowerStatus` | `/sys/class/power_supply` (a battery reporting `Discharging`) |
| Pause on metered connection | WinRT connection cost (fixed or variable) | not detected yet (needs NetworkManager over D-Bus); the setting has no effect |
| Secret storage | Credential Manager | Secret Service, otherwise the `0600` file |

## Environment variables

| Variable | Flag | Default |
|---|---|---|
| `RH_NODE_API_URL` | `--api-url` | `https://api.runharvester.com` |
| `RH_NODE_SITE_URL` | `--site-url` | `https://app.runharvester.com` |
| `RH_NODE_DATA_DIR` | `--data-dir` | per-user data directory |
| `RH_NODE_SECRET_STORE` | `--secret-store` | `auto` (`file` forces the owner-only file) |
| `RH_NODE_UPDATE_MANIFEST_URL` | `--update-manifest-url` | `https://runharvester.com/node/releases/manifest.json` |
| `RUST_LOG` | | `info` |
