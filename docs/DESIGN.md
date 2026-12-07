# Design reference (desktop app → mobile app)

The desktop app is the design source of truth for the product's identity: palette, type, the route, the status dot, the
motion. The desktop moved to a glass look on macOS and Windows 11 (below); **the mobile app is still in its previous
style** (see "Mobile differences"): a bottom bar instead of the sidebar and a system status bar instead of a title bar.
It has not been moved to glass.
The first-run screen is in [images/desktop-sign-in.png](images/desktop-sign-in.png); the Android app is shown in the
[node-mobile README](https://github.com/RunHarvester/node-mobile#readme).

Do not design from memory. Run the app and look ([BUILDING.md](BUILDING.md#run-from-source); `RH_NODE_DATA_DIR` gives
a throw-away profile, `RH_NODE_THEME` forces a theme).

## What the app looks like

- **Glass, quiet and dense.** Translucent window, sidebar and compact column over the system's blur, nearly opaque
  cards for data, an even hairline edge, no light stripe along the top and no shadow on cards or buttons. No neon glows, no rainbow highlights, no glass on glass beyond two levels, no
  animated backgrounds, no Material ripples, no big round buttons, no orb on the main screen. Text is small and quiet:
  13–14 px body, 11 px labels, one 18 px bold status title; the density is that of the flat design it replaced.
- **Colour** comes from `crates/rh-node-app/src/theme.rs`, light or dark by the system (`RH_NODE_THEME=light|dark`
  forces one). The brand red is for the primary action, toggles, sliders and the logo. **Green means "sharing"**; red
  on the status would read as an error.
- **Fonts:** Manrope for text, IBM Plex Mono for badges, values on sliders, weekday labels and the version, on every OS.
- **Radii** (`theme.rs` tokens, not call sites): 3 badge, 6 control (buttons, menu rows, the sidebar's selection plate), 8 card, 10 overlay (menu, dialog, tooltip), 2 a flag.
- **Flags:** a 16 x 12 colour flag with a hairline edge stands before the country code in *Websites see*
  (`widgets::flag`). The 249 ISO 3166-1 alpha-2 flags are PNGs built into the binary (`assets/flags/`, about 100 KB;
  source and MIT licence in `assets/flags/README`); GPUI paints an `svg()` as a one-colour mask and Windows has no
  emoji flags, so neither is used. A code without a flag (empty, `T1`, `XX`) is shown as text only.
- **Icons:** Lucide, 24 px grid, 2 px stroke (`crates/rh-node-app/src/icons.rs`).

## Materials

The blur is made by the system, never by the app: macOS blurs the window (`Blurred`), Windows 11 22H2+ paints,
behind it, the system's **Acrylic**, `DWMSBT_TRANSIENTWINDOW`, which blurs the windows and the wallpaper behind the
app (`DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE)` plus the frame extended over the client area). Windows turns
an inactive window's Acrylic solid by itself. Which material applies is one pure function, `material::choose`; `RH_NODE_MATERIAL=glass|opaque` overrides it for debugging
(glass is still refused where the OS has no backdrop).

| Where | Material |
|---|---|
| macOS | glass |
| Windows 11 22H2+ (build ≥ 22621) with "Transparency effects" on | glass |
| Windows 11 with the switch off, Windows 10, Windows 11 21H2 | matte |
| Linux | matte |

"Transparency effects" (Windows `EnableTransparency`) and "Reduce transparency" (macOS) are read when the app starts
and when its window is activated, never polled. **Matte** is the same palette laid over the opaque canvas
(`Theme::matte`): the same edges, radii, rims and shadows, only without the see-through. Windows draws the Acrylic
itself, so GPUI's own `Transparent` background (an accent that paints black behind the window) is not used; the window
stays `Opaque` for GPUI and carries the backdrop from DWM.

**Surface levels** (`Theme`): `canvas` is the window tint over the blur (about 50 % dark, 45 % light, so the blur is
plain to see and the text stays readable); `sunken` is the sidebar and the bar over the content; `surface` is a card,
nearly opaque (95 %), as the content area of Finder is; `control`, `selected` and `hover` are the second level, only
for small things (buttons, the sidebar plate); `raised` is for menus, dialogs and tooltips and is opaque, so the content under them never ghosts
through their text; it is the same colour as a card, so a menu reads as one more card. There is no top rim and no
shadow on cards, buttons or the sidebar plate: an even hairline `border` is all they have. The only shadow is
`Theme::overlay_shadow` under overlays: one, blur 24 px, alpha 12 %.

**Why the cards are nearly opaque.** GPUI adds the alpha of stacked quads instead of compositing it, so over a bright
backdrop a translucent fill on the window tint comes out darker than the tint, and numbers should not sit on a moving
backdrop anyway. The window, the sidebar and the compact column are the glass; cards, controls and the selection plate
are almost solid, in both themes.

## The route — read this twice

```
RunHarvester  ──────  This computer / This phone  ──────  Websites
```

Jobs come from **RunHarvester**, leave through **this device**, and websites see this device's IP. The device is in the
**middle**, its tile has a brighter border and a bold label. It is never `This phone → RunHarvester → Websites`.
Tiles are 34 px (rounded 8, 1 px border), the wires are 2 px. While sharing the wires are green with a short light
running along them from RunHarvester towards the websites (1.4 s loop). Broken (error) wires are red with a ✕ badge.

## Main screen (the compact column, and Home)

The window opens as this one column: two cards on the window (the state with the route, and the facts with today's
traffic), the account row above them and the *Show details* button below. The same cards are **Home** in the wide
window, laid out as a grid (below), where the account moves to the sidebar. On Windows the bar is 36 px on its own
plate (`sunken`) with a hairline under it; on macOS the top 28 px are the same plate and hairline with the traffic
lights in it (no bar of our own is drawn).

1. **Account row:** 32 px initials avatar, e-mail (semibold), under it the device icon + node name + pencil (tap to
   rename in place), ⋮ icon button on the right. A long e-mail or node name ends in an ellipsis (`widgets::ellipsize`).
2. **Status:** an 8 px dot (a soft ring pulses out of it every 1.8 s while sharing) + the title (18 px bold), the reason
   under it (13 px, secondary), then small buttons: the status action (primary, e.g. *Resume now*, *Retry now*) and
   *Stop sharing* (outlined) or *Start sharing* (primary). The block fades and slides in 4 px (220 ms) when the state
   changes. There is no power button or switch.
3. **Route** (above).
4. **Facts**, 26 px rows, label left (secondary) and value right: *Websites see* (IP · flag and country code), *Sharing for*, *Last
   connection*, *Limits* (›, amber "No limit set" when empty), *Access* (›), *Scraping credits* (Soon badge).
5. **Today:** small section label, then *Speed now*, *Traffic today*, *This hour*, *Connections*.
6. *Show details* (full-width outlined button) opens the wide window.

## Wide window (the details)

As in Finder, a glass sidebar runs the **full height** of the window, over the strip of the title bar too, and the
section sits to the right of it on the whole width, with even 16 px margins and no centred fixed-width column. The
window opens at 800 x 520 (`ui::DETAILS_WIDTH`, `DETAILS_HEIGHT`) so there are no empty bands around the content;
collapsing returns to the 320 x 740 column.

- **Sidebar, 220 px:** the logo and the app name in the title strip (on macOS the strip is left to the traffic lights);
  the account (avatar, e-mail, device name, the menu button; long text ends in an ellipsis); a grey section title
  (*Node*); *Home*, *Activity*, *Access*, *Limits* (16 px Lucide icon and name, 36 px rows); at the bottom a short live
  status (a dot, the state, the speed now) and *Hide details*, over a hairline. The chosen section sits on a light
  plate (radius 6, hairline edge) that fades in under it in 180 ms; hover tints the other rows.
- **Bar over the content:** 36 px (28 on macOS), the title of the current section on the `sunken` plate and the
  window's buttons on the right, parted from the content by a hairline, so the bar never merges with the content's
  colour. Its drag area and buttons behave as before (Windows runs minimise, maximise with Snap Layouts, close, and the
  drag with Aero Snap); only the drawing changed. The drag areas and buttons are laid over the top of the window by the
  uncached root (`ui/titlebar.rs`), the look is drawn by `AppView`.
- **Home:** a grid. On top, across the whole width, the card with the state, the actions and the route; below it two
  cards side by side, the facts (*Websites see*, *Sharing for*, ...) and *Today*; when the content area is narrower
  than two 250 px columns they stack.
- The section scrolls in the rest and fades and slides in (220 ms) when chosen. The chosen section and the open or
  closed state are remembered (`desktop.json`: `details_open`, `section`; a file from before the sidebar opens on
  Home). The update banner, when there is one, is a card at the top of the content (and of the compact column).

- **Activity:** card with *Download* / *Upload* (8 px legend dot, 26 px semibold value, `Mbit/s` unit), the live chart
  (30 s, grid, scale on the top line), a three-cell strip (*Traffic today*, *Connections now*, *Connections today*,
  20 px values, thin dividers), and *Traffic today by hour* (24 bars, 2 px radius, future hours dimmed).
- **Access:** list panel (*People with access*, note on the right), the owner row (avatar, *You*, e-mail, green mono
  `owner` badge), explanation and the primary button.
- **Limits:** list panel *Your limits*: speed and daily-cap sliders (red track, white knob, mono value), the 7×24
  schedule grid (mono weekday labels, red cells), toggles with a 32 px icon tile, a title and a hint.
- **Menu (⋮):** an overlay card on the card surface (radius 8, hairline border, soft shadow; under the button in the compact window,
  under the account in the sidebar; the button toggles it, and a click outside only closes it): toggles with icon + title + hint, *Check for updates*,
  *Open runharvester.com*, *Version* (mono), *Sign out*, *Quit*.

**Dialogs** (About, the first-close hint) are centred on a scrim over the whole window, opaque, on the same card
surface (radius 10, 20 px padding). Their width is definite (at most 380 px, 16 px clear of the window edge) and so is
the width of every text in them, because GPUI measures text against a percentage width as one line; long values
(the data folder) end in an ellipsis (`widgets::ellipsize`), the copyright line wraps, and the button sits under it.

## First run

Centred column: a red gradient logo tile (80 px, white mark; while waiting a brand-red quarter arc spins around it
every 1.1 s), a 24 px semibold title, a secondary paragraph, the route strip (green, still), the primary button with
the external-link icon, and two step dashes + *Step 1 of 2*. Step 2: two option rows (selected: brand border and soft
brand fill, check mark), the autostart toggle, a primary *Continue*. Screens fade in 4 px / 220 ms.

## Motion

Everything is ease-out (`cubic-bezier(0.2, 0, 0, 1)`). 120 ms for hover/press tints, 180 ms for state changes (toggle
knob, the sidebar plate), 220 ms for panels and entries, 480 ms for data (speed numbers, meters, hourly bars:
a jump in volume must read as growth, not a flicker). Continuous motion is limited to the status dot ring, the route
wires and the sign-in arc. An untouched screen draws nothing; the hover tints and the sidebar plate are 120–180 ms
transitions that ask for frames only while they run.

## Budget

Glass must cost nothing the user can feel; the blur is the compositor's, so the budget is about our own drawing.

- Window open, node stopped, nothing touched for 60 s: average CPU ≤ 1 % of a core, **0 renders**.
- Window hidden or minimized for 60 s: 0 renders.
- Working set grows by at most 5 MB in 60 minutes.
- No new continuous animation: the status ring, the route light and the chart keep their rates.

Every render of the window root logs one line to the trace target `rh_node_app::frames`.
`scripts/measure-desktop-idle.ps1` starts the built app with `RUST_LOG=rh_node_app::frames=trace`, counts those lines and
samples CPU and working set (`-Seconds 60`; `-Minimized` for the hidden case; exit code 0 within budget, 1 over).

## Mobile differences, and only these

The identity is the desktop's: the palette, Manrope and IBM Plex Mono, the route *RunHarvester → This phone → Websites*, the status
dot, the running light, the tab logic. The phone adds some depth on top of it, kept restrained: tight gaps, moderate rounding, no hard cut under the
bar.

- **Shape:** radii 12 / 16 / 20 (control, card, hero card); buttons 12-14; the bar 28. Not bubbly.
- **Spacing:** cards sit 10 px apart; a card pads its content by 16-20 px.
- **Surfaces:** cards fade from a lighter top-left to a darker bottom-right; the primary button is a red gradient with a soft
  shadow; the page has a faint brand glow at the top; the hero card carries a glow in the colour of its state (green sharing,
  amber connecting, red broken).
- **Hero card on Home:** the state in 27 px type, the reason, the route with a bigger glowing *This phone* tile, full-width buttons.
- **Stat tiles:** speed, traffic today (the daily cap as a meter), this hour, connections: a small caption, a 25 px number.
- **Activity:** 34 px speeds, a chart with a gradient fill and a halo on the newest point, bars with a gradient.
- **Controls:** 50 × 30 switches, a 26 px slider knob on an 8 px track, 52 px fields and buttons, a press shrinks a button by 3 %.
- **Bottom bar:** a floating pill with a highlight that glides under the selected tab. It sits **over** the content: the list runs
  under it and fades out in a 36 px scrim in the page colour, and every list leaves room for it at its end (`tabBarInset`), so
  nothing is cut by a hard line.
- **Motion is paid for:** the running light and the dot's ring move only while data moves (an idle connected route stands still),
  at 24 steps a second; the chart slides at 30. The `docs/MOBILE.md` of node-mobile has the numbers.
- Touch sizes: rows 44 px, buttons 40/50, the system status bar replaces the window chrome.

The Android demo build (`test/preview_main.dart` in node-mobile) renders every screen with fake data, without a
server; use it to compare the two apps side by side.
