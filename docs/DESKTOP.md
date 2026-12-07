# RunHarvester Node — desktop app (`rh-node-app`)

GPUI shell over `rh-node-core`. Runs as the signed-in user: no admin rights, no system service.

First-run screen: [images/desktop-sign-in.png](images/desktop-sign-in.png). The look and the motion are written down in
[DESIGN.md](DESIGN.md).

## Behaviour

- The window opens as one narrow column: state with a Start/Stop sharing button, the route
  RunHarvester → this computer → websites, the address and country websites see, how long the node has been sharing,
  the last connection, limits, access and today's traffic in words. **Show details** widens the window: a glass sidebar
  (account, Home, Activity, Access, Limits, live status) and the chosen section across the whole width; the choice is
  remembered. The country in *Websites see* has its flag (`assets/flags/README` has the source and licence).
- The exit address comes from `https://www.cloudflare.com/cdn-cgi/trace` over this computer's own connection, each time
  the node starts sharing. Nothing about the jobs is sent.
- Closing the window hides it to the tray; the node keeps running. The first close shows a one-time hint.
- Tray menu: state text, Turn on/off, Pause for 1 hour, Open RunHarvester Node, Quit. On Windows a double click on
  the icon also opens the window.
- Launch at login is off by default and offered on the first run; it registers for the current user only
  (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, or `~/.config/autostart/*.desktop`). Known issue: in the
  Microsoft Store (MSIX) build this registry entry is most likely ignored, because packaged apps start at login through
  a `windows.startupTask` extension, which the package does not declare yet.
- Light and dark themes follow the system. All strings live in `src/strings.rs`.
- Desktop-only flags (switch position, tray hint shown, first run done, details open) are kept in `desktop.json` next to the
  core `settings.json`.
- Same overrides as the CLI: `RH_NODE_API_URL`, `RH_NODE_SITE_URL`, `RH_NODE_DATA_DIR`; `RUST_LOG` for logs.
- `RH_NODE_DEBUG_OVERLAY=1` (also in release) shows a small block in the bottom-right corner of the window: frames per
  second (renders of the window root; an untouched window reads 0), the time of the last frame in ms, the process's CPU
  (% of one core), working set and private memory. It redraws once a second from a timer that exists only while the
  overlay is on; without the variable there is no overlay, no timer and no frame of its own. It takes no mouse input.
  For the budget numbers use `scripts/measure-desktop-load.ps1`, which counts renders from outside.

## Updates

`src/update_status.rs::start_updater` is the single integration point: it returns the `UpdateStatus` watch channel the
window renders (banner, *Restart now*, the *Update required* reason) and the `UpdateCommand` sender the window uses
(*Restart now*, *Check for updates*). The updater itself is `rh-node-update` from node-core.

The Microsoft Store build (`--no-default-features --features store`) never starts the updater: the menu says
"Updates are delivered by Microsoft Store" instead of offering *Check for updates*, and a gateway refusal for an old
version asks the user to update in the Store. Without the default `self-update` feature, `rh-node-update` cannot
download or install anything either.

## Icon

`build.rs` embeds `assets/runharvester-node.ico` as icon resource 1 (build dependency `winresource`; needs `rc.exe`
from the Windows SDK, present with the MSVC toolchain). GPUI uses that resource for the window and the tray loads it
by ordinal. On Linux the tray decodes `assets/runharvester-node.png`; the window icon comes from the `.desktop` file
whose `StartupWMClass` matches the app id `com.runharvester.node`.

## macOS

Built by the release workflow as an unsigned, not notarized universal bundle; not yet tested on a real Mac (see
[BUILDING.md](BUILDING.md#macos) for the requirements and the order of `packaging/macos/*.sh`). The app is a universal `RunHarvester Node.app` (bundle id `com.runharvester.node`, macOS 11+).

- Battery: detected (`IOPSGetTimeRemainingEstimate`), so "pause on battery" works. A metered network is not detected;
  that limit never fires on macOS.
- Menu-bar icon: monochrome template images `assets/runharvester-node-template.png` (18 px) and
  `assets/runharvester-node-template@2x.png` (36 px), black on transparent so the system tints them.
- Self-update replaces the whole bundle: the zip is unpacked with `ditto -x -k` next to the app, the old bundle is
  renamed to `.old`, the new one renamed into place, `.old` deleted, and `open -n` starts the new copy. A leftover
  `.old` or staging folder from an interrupted swap is removed at the next start.
- The app does not update itself, and says why, in two cases: it runs from the disk image (`/Volumes/...`) or from
  Gatekeeper's App Translocation copy (`.../AppTranslocation/...`), so the owner must move it to Applications first; or
  the folder that holds the app is not writable. The running version keeps working. A development build outside an
  `.app` has no self-update at all.

## Building on Linux

GPUI and the tray need system libraries (Debian/Ubuntu names):

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libx11-xcb-dev libxcb1-dev libvulkan-dev libfontconfig-dev libfreetype-dev libssl-dev \
  libgtk-3-dev libayatana-appindicator3-dev
```

At runtime the tray needs `libayatana-appindicator3-1` (or `libappindicator3-1`) and a desktop with a
StatusNotifier host (GNOME needs the AppIndicator extension). Without one the app still runs as a plain window.
The tray runs on its own GTK thread because libappindicator needs a GTK main loop that GPUI does not provide.

Known Linux limitation: GPUI has no "hide window" call, so closing the window minimises it instead of hiding it.
