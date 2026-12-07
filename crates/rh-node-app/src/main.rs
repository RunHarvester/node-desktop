//! RunHarvester Node desktop app: a thin GPUI shell over `rh-node-core`. Runs as the signed-in user, without admin
//! rights or a system service; closing the window keeps the node running in the tray.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod controller;
mod flags;
mod fonts;
mod icons;
mod material;
mod prefs;
mod process_stats;
mod single_instance;
mod strings;
mod theme;
mod tray;
mod ui;
mod update_status;
mod view_model;
mod window_limits;
mod window_visibility;

use std::{path::PathBuf, sync::Arc};

use anyhow::Context as _;
use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, prelude::*, px, size,
};
use rh_node_core::{Node, NodeConfig, SecretBackend};

use crate::{
    icons::Assets,
    tray::{Tray, TrayModel},
    ui::{AppView, DebugOverlay, DecorView, SharedDecor, Shell, debug_overlay_enabled},
};

/// Same overrides as the `rh-node` CLI, so both can point at a staging server or share a data directory.
const ENV_API_URL: &str = "RH_NODE_API_URL";
const ENV_SITE_URL: &str = "RH_NODE_SITE_URL";
const ENV_DATA_DIR: &str = "RH_NODE_DATA_DIR";
const ENV_SECRET_STORE: &str = "RH_NODE_SECRET_STORE";
const SECRET_STORE_FILE: &str = "file";

/// Opens as the single main column; "Show details" widens it to `ui::DETAILS_WIDTH` by `ui::DETAILS_HEIGHT`.
const WINDOW_SIZE: (f32, f32) = (320., ui::COMPACT_HEIGHT);
const WINDOW_MIN_SIZE: (f32, f32) = (320., 520.);
const APP_ID: &str = "com.runharvester.node";

fn config() -> anyhow::Result<NodeConfig> {
    let data_dir = match std::env::var_os(ENV_DATA_DIR) {
        Some(dir) => PathBuf::from(dir),
        None => NodeConfig::default_data_dir()?,
    };
    let mut config = NodeConfig::new(data_dir);

    if let Ok(url) = std::env::var(ENV_API_URL) {
        config.api_url = url;
    }

    if let Ok(url) = std::env::var(ENV_SITE_URL) {
        config.site_url = url;
    }

    if std::env::var(ENV_SECRET_STORE).is_ok_and(|store| store == SECRET_STORE_FILE) {
        config.secret_backend = SecretBackend::File;
    }

    Ok(config)
}

fn main() -> anyhow::Result<()> {
    rh_node_core::logging::init_tracing();

    let config = config()?;
    let _instance = match single_instance::claim(&config.data_dir).context("cannot open the node data directory")? {
        single_instance::Instance::First(guard) => guard,
        single_instance::Instance::AlreadyRunning => {
            tracing::info!("RunHarvester Node is already running; showed its window");
            return Ok(());
        }
    };
    let runtime = tokio::runtime::Runtime::new().context("cannot start the async runtime")?;
    let node = Arc::new(Node::new(config).context("cannot open the node data directory")?);
    let handle = runtime.handle().clone();

    let application = Application::new().with_assets(Assets);

    // A click on the Dock icon while the window is hidden brings it back, the way the tray's "Open" does.
    #[cfg(target_os = "macos")]
    application.on_reopen(|_| tray::send(tray::TrayCommand::Open));

    application.run(move |cx: &mut App| {
        fonts::register(cx);
        ui::bind_keys(cx);

        if let Err(error) = open_window(cx, node, handle) {
            tracing::error!(%error, "could not open the window");
            cx.quit();
        }
    });

    Ok(())
}

fn open_window(cx: &mut App, node: Arc<Node>, runtime: tokio::runtime::Handle) -> anyhow::Result<()> {
    let updates = update_status::start_updater(&runtime, Arc::clone(&node));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)),
            cx,
        ))),
        window_min_size: Some(size(px(WINDOW_MIN_SIZE.0), px(WINDOW_MIN_SIZE.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        window_decorations: Some(WindowDecorations::Client),
        window_background: material::detect(),
        is_resizable: true,
        app_id: Some(APP_ID.to_owned()),
        ..Default::default()
    };
    let window = cx.open_window(options, |window, cx| {
        let decor = SharedDecor::default();
        let app = cx.new(|cx| AppView::new(node, runtime, updates, decor.clone(), window, cx));
        let layer = cx.new(|_| DecorView::new(decor));

        let overlay = debug_overlay_enabled().then(|| cx.new(DebugOverlay::new));

        cx.new(|_| Shell::new(app, layer, overlay))
    })?;
    window.update(cx, |_, window, _| material::attach(window))?;

    let initial = TrayModel {
        state: strings::STATE_CONNECTING.to_owned(),
        node_on: false,
        can_toggle: false,
    };

    // Without a tray (e.g. no StatusNotifier host on a Linux desktop) the app still works as a plain window.
    match Tray::new(&initial) {
        Ok(tray) => window.update(cx, |shell, _, cx| {
            shell.app.update(cx, |view, cx| {
                view.attach_tray(tray);
                cx.notify();
            });
        })?,
        Err(error) => tracing::warn!(%error, "no tray icon; closing the window will hide it without a way back"),
    }

    cx.activate(true);

    Ok(())
}
