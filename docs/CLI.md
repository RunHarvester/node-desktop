# `rh-node` command reference

`rh-node` is the headless RunHarvester Node: the same core as the desktop app, without a window. Use it on Linux
servers, or on Windows when you prefer a terminal. Installation and a systemd **user** service are in
[HEADLESS.md](HEADLESS.md).

```
rh-node [OPTIONS] <COMMAND>
```

## Quick start

```sh
rh-node login            # opens the browser; on a server without one: rh-node login --manual
rh-node run              # carries traffic until Ctrl-C or SIGTERM
```

## Commands

### `login`

Signs in with your RunHarvester account and registers this computer as a node. A device key is created on first
sign-in and kept with the refresh token in the OS keychain (or the owner-only file, see `--secret-store`).

| Option | Meaning |
|---|---|
| `--manual` | For machines without a browser: open the printed link on any device, approve, and paste the code shown there |

### `run`

Runs the node in the foreground. It connects to the gateway, reconnects with backoff when the network drops, applies
your limits, and installs signed updates when no session is open. Stops on Ctrl-C or SIGTERM.

Exit codes:

| Code | Meaning |
|---|---|
| 0 | Stopped normally |
| 3 | Needs you: signed out, access revoked on the website, or an update that cannot be installed automatically. Restarting will not help — sign in again or update |
| other | Unexpected error; see the log |

### `status`

Shows the sign-in, node id and name, where secrets are kept, the data directory, today's traffic and the limits.
It reads local state only and does not contact the server.

```
Signed in:     yes
Node id:       0b6f4c1e-...
Node name:     office-server
Secrets:       OS keychain
Data dir:      /home/me/.local/share/runharvester-node
Today:         412.3 MB up, 3.1 GB down, 57 sessions
```

### `logout`

Revokes the sign-in on the server and wipes the refresh token and device key from this computer. The node disappears
from the online list; sign in again to bring it back.

### `limits show` / `limits set`

Owner-side limits. `set` changes only the options you pass; a running `rh-node run` picks them up after a restart.
Everyone else's traffic through the node is held to the web in any case: TCP 80 and 443, UDP 443, public addresses.

| Option | Example | Meaning |
|---|---|---|
| `--max-mbit <N\|off>` | `--max-mbit 20` | Speed cap per direction, megabits per second |
| `--daily-gb <N\|off>` | `--daily-gb 10` | Daily volume cap, both directions together |
| `--schedule "<days> <HH:MM-HH:MM>"` | `--schedule "mon-fri 09:00-18:00"` | Carry traffic only inside these windows; repeat the option for several windows; replaces the current schedule |
| `--clear-schedule` | | Carry traffic at any time |
| `--pause-on-battery <true\|false>` | `--pause-on-battery true` | Pause while running on battery |
| `--pause-on-metered <true\|false>` | `--pause-on-metered true` | Pause on a metered connection (Windows; not detected on Linux) |
| `--upload-mbit <N\|off>` | `--upload-mbit 10` | Upload speed, megabits per second; 20 unless changed, `off` removes the limit |
| `--monthly-gb <N\|off>` | `--monthly-gb 300` | Monthly volume, both directions together, per local calendar month; the node pauses ("monthly data volume reached") and a new month lifts it |
| `--allow-udp <true\|false>` | `--allow-udp false` | Carry QUIC (UDP 443); off, the node does not announce UDP and browsers use TCP through it. On by default |
| `--allow-local-network <true\|false>` | `--allow-local-network true` | Let your own tasks reach the private networks of this LAN (`10/8`, `172.16/12`, `192.168/16`) on any port; off by default, only you can switch it on and only on this device. The loopback, `localhost` and this machine stay closed |

```sh
rh-node limits set --max-mbit 50 --daily-gb 20 --schedule "mon-fri 08:00-20:00" --schedule "sat-sun 10:00-14:00"
rh-node limits show
```

### `update check` / `update apply`

`check` looks for a newer signed release. `apply` downloads, verifies the signature and checksum, and installs it now,
even when automatic install is off. Older versions are never installed.

## Global options

Every command accepts these; each also reads an environment variable.

| Option | Environment | Default |
|---|---|---|
| `--api-url` | `RH_NODE_API_URL` | `https://api.runharvester.com` |
| `--site-url` | `RH_NODE_SITE_URL` | `https://app.runharvester.com` |
| `--data-dir` | `RH_NODE_DATA_DIR` | per-user data directory |
| `--secret-store auto\|file` | `RH_NODE_SECRET_STORE` | `auto` (OS keychain, falls back to the owner-only file) |
| `--update-manifest-url` | `RH_NODE_UPDATE_MANIFEST_URL` | `https://runharvester.com/node/releases/manifest.json` |
| | `RUST_LOG` | `info` |

Plain `http://` URLs are refused unless they point to loopback.

## What the node never does

- It does not open inbound ports and does not need admin rights.
- It refuses private, local and link-local addresses, checked after its own DNS lookup.
- It does not record or log which sites were visited; only traffic volume is kept.
