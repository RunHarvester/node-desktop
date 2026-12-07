//! The window's root view: holds what the panes render and wires core channels, the updater and the tray in.

use std::{collections::VecDeque, path::PathBuf, sync::Arc, time::Instant};

use chrono::Utc;
use gpui::{App, Context, Entity, FontWeight, Window, div, prelude::*};
use rh_node_core::{AccessEntry, AccountInfo, Node, NodeState, NodeStats, Settings};
use tokio::{
    sync::{mpsc, watch},
    task::AbortHandle,
};

use super::{FocusNext, FocusPrevious, controls::KeyboardFocus, decor::SharedDecor, text_input::TextInput};
use crate::{
    controller::NodeController,
    fonts, material,
    prefs::{DesktopPrefs, Section},
    theme::{LEADING_BODY, TEXT_BODY, Theme},
    tray::{self, Tray, TrayCommand, TrayModel},
    update_status::{UpdateChannels, UpdateCommand, UpdateStatus},
    view_model::{
        activity::LIVE_HISTORY,
        status::{StatusView, status_view},
    },
    window_visibility,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    SignIn,
    Waiting,
    Mode,
    Main,
}

pub struct SignIn {
    pub url: Option<String>,
    pub copied: bool,
    pub task: AbortHandle,
}

/// A note under a form: our own title, and a text that may be the server's message shown as is.
#[derive(Debug, Clone)]
pub struct Notice {
    pub title: Option<&'static str>,
    pub text: String,
    pub is_error: bool,
}

#[derive(Default)]
pub struct AccessPane {
    pub entries: Option<Vec<AccessEntry>>,
    pub loading: bool,
    pub notice: Option<Notice>,
}

pub struct AppView {
    pub(super) controller: NodeController,
    pub(super) data_dir: PathBuf,
    pub(super) prefs: DesktopPrefs,
    pub(super) settings: Settings,
    pub(super) state: NodeState,
    pub(super) stats: NodeStats,
    pub(super) live_samples: VecDeque<u64>,
    pub(super) live_up_samples: VecDeque<u64>,
    /// When the node last started sharing; kept through a pause because the tunnel stays up.
    pub(super) online_since: Option<Instant>,
    /// What websites see from this computer, refreshed each time the node starts sharing.
    pub(super) exit: Option<rh_node_core::ExitAddress>,
    pub(super) sample_seq: u64,
    pub(super) update: UpdateStatus,
    pub(super) update_commands: mpsc::UnboundedSender<UpdateCommand>,
    pub(super) account: Option<AccountInfo>,
    pub(super) menu_open: bool,
    pub(super) close_hint: bool,
    pub(super) about_open: bool,
    pub(super) visible: bool,
    pub(super) sign_in: Option<SignIn>,
    pub(super) sign_in_error: Option<String>,
    pub(super) offer_autostart: bool,
    pub(super) name_field: Option<Entity<TextInput>>,
    pub(super) access: AccessPane,
    pub(super) limits_error: Option<String>,
    /// The warning shown before the local network switch turns on.
    pub(super) lan_warning_open: bool,
    pub(super) tray: Option<Tray>,
    pub(super) decor: SharedDecor,
    tray_model: Option<TrayModel>,
}

impl AppView {
    pub fn new(
        node: Arc<Node>,
        runtime: tokio::runtime::Handle,
        updates: UpdateChannels,
        decor: SharedDecor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let data_dir = node.config().data_dir.clone();
        let prefs = DesktopPrefs::load(&data_dir);
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        // The window can come back without the tray (taskbar on Linux, where hiding only minimises).
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                // The system's "transparency effects" switch is read when the owner comes back, never polled.
                material::refresh(window);

                if cfg!(windows) && !this.visible {
                    this.undo_stray_show(window, cx);
                } else {
                    this.visible = true;
                }
            }

            cx.notify();
        })
        .detach();
        cx.observe_window_bounds(window, |this, window, cx| {
            if cfg!(windows) && !this.visible {
                this.undo_stray_show(window, cx);
            }

            this.clamp_compact_width(window);
        })
        .detach();

        let weak = cx.entity().downgrade();

        window.on_window_should_close(cx, move |window, cx| {
            weak.update(cx, |this, cx| this.on_close_requested(window, cx)).ok();
            false
        });

        Self::watch(node.subscribe_state(), cx, |this, state, cx| {
            this.on_state(state, cx);
            true
        });
        Self::watch(node.subscribe_stats(), cx, |this, stats, _| this.on_stats(stats));
        Self::watch(updates.status, cx, |this, update, _| {
            let changed = this.update != update;

            this.update = update;
            changed
        });
        Self::listen_to_tray(window, cx);

        let mut view = Self {
            settings: node.settings(),
            state: node.state(),
            stats: node.stats(),
            account: node.account(),
            controller: NodeController::new(node, runtime),
            live_samples: VecDeque::from(vec![0; LIVE_HISTORY]),
            live_up_samples: VecDeque::from(vec![0; LIVE_HISTORY]),
            online_since: None,
            exit: None,
            sample_seq: 0,
            update: UpdateStatus::Idle,
            update_commands: updates.commands,
            menu_open: false,
            close_hint: false,
            about_open: false,
            visible: true,
            sign_in: None,
            sign_in_error: None,
            offer_autostart: false,
            name_field: None,
            access: AccessPane::default(),
            limits_error: None,
            lan_warning_open: false,
            tray: None,
            tray_model: None,
            decor,
            data_dir,
            prefs,
        };

        if view.state != NodeState::SignedOut && view.prefs.node_enabled {
            view.controller.start();
        }

        view.resize_for_details(window);

        if view.prefs.details_open && view.prefs.section == Section::Access {
            view.load_access(cx);
        }

        view
    }

    /// Mirrors a core `watch` channel into the view; tokio's watch works from any executor. A hidden window keeps
    /// the data current but skips drawing it. `apply` says whether anything the window shows changed: a channel
    /// that publishes the same value again (the stats tick once a second) must not redraw the window.
    fn watch<T: Clone + Send + Sync + 'static>(
        mut receiver: watch::Receiver<T>,
        cx: &mut Context<Self>,
        apply: impl Fn(&mut Self, T, &mut Context<Self>) -> bool + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            while receiver.changed().await.is_ok() {
                let value = receiver.borrow_and_update().clone();
                let alive = this.update(cx, |view, cx| {
                    let changed = apply(view, value, cx);

                    view.sync_tray();

                    if changed && view.visible {
                        cx.notify();
                    }
                });

                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn listen_to_tray(window: &mut Window, cx: &mut Context<Self>) {
        let mut commands = tray::commands();

        cx.spawn_in(window, async move |this, cx| {
            while let Some(command) = commands.recv().await {
                let alive = this.update_in(cx, |view, window, cx| view.on_tray(command, window, cx));

                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn attach_tray(&mut self, tray: Tray) {
        self.tray = Some(tray);
        self.tray_model = None;
        self.sync_tray();
    }

    fn on_state(&mut self, state: NodeState, cx: &mut Context<Self>) {
        let was_signed_out = self.state == NodeState::SignedOut;

        let connected = matches!(state, NodeState::OnlinePrivate | NodeState::Paused { .. });
        let started_sharing = state == NodeState::OnlinePrivate && self.state != NodeState::OnlinePrivate;

        self.online_since = if connected {
            self.online_since.or_else(|| Some(Instant::now()))
        } else {
            None
        };
        self.state = state;
        self.account = self.controller.node.account().or(self.account.take());
        self.settings = self.controller.node.settings();

        if started_sharing {
            self.refresh_exit(cx);
        }

        if self.state == NodeState::SignedOut {
            self.account = None;
            self.access = AccessPane::default();
        } else if was_signed_out && self.prefs.section == Section::Access && self.prefs.details_open {
            self.load_access(cx);
        }
    }

    /// Whether the window has anything new to show: other counters, or a chart that moves.
    fn on_stats(&mut self, stats: NodeStats) -> bool {
        let seen = self.sample_seq;

        self.live_samples.push_back(stats.speed_down_bytes_per_sec);
        self.live_up_samples.push_back(stats.speed_up_bytes_per_sec);

        for samples in [&mut self.live_samples, &mut self.live_up_samples] {
            while samples.len() > LIVE_HISTORY {
                samples.pop_front();
            }
        }

        // The scroll tween redraws the whole view every frame; a flat zero chart looks the same after a scroll.
        if self
            .live_samples
            .iter()
            .chain(&self.live_up_samples)
            .any(|sample| *sample != 0)
        {
            self.sample_seq += 1;
        }

        let changed = self.stats != stats || self.sample_seq != seen;

        self.stats = stats;
        changed
    }

    fn on_tray(&mut self, command: TrayCommand, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            TrayCommand::Toggle => self.toggle_node(cx),
            TrayCommand::PauseHour => self.pause_for_hour(),
            TrayCommand::Open => self.show_window(window, cx),
            TrayCommand::Quit => self.quit(window, cx),
        }
    }

    pub(super) fn show_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.visible = true;
        window_visibility::show(window, cx);
        cx.notify();
    }

    pub(super) fn hide_window(&mut self, window: &mut Window, cx: &mut App) {
        self.visible = false;
        window_visibility::hide(window, cx);
    }

    /// GPUI 0.2 shows the window itself when its monitor goes away (`WM_DISPLAYCHANGE`, e.g. an HDMI unplug), even
    /// while it sits in the tray. A hidden Windows window has no taskbar button, so only `show_window` may show it.
    fn undo_stray_show(&self, window: &mut Window, cx: &mut Context<Self>) {
        // Deferred: hiding inside GPUI's message handler would race its own ShowWindow call.
        cx.spawn_in(window, async move |this, cx| {
            this.update_in(cx, |view, window, cx| {
                if !view.visible {
                    window_visibility::hide(window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn on_close_requested(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu_open = false;

        if self.prefs.close_hint_shown {
            self.hide_window(window, cx);
        } else {
            self.close_hint = true;
            cx.notify();
        }
    }

    /// Continuous animations (pulse, spinner, flowing route) run only while someone can see them. They pause under
    /// the menu and the dialog: the decoration layer paints above the whole view and would show through.
    pub(super) fn animating(&self, window: &Window) -> bool {
        self.visible
            && !window_visibility::is_minimized(window)
            && !self.menu_open
            && !self.close_hint
            && !self.about_open
    }

    pub(super) fn status(&self) -> StatusView {
        status_view(&self.state, self.prefs.node_enabled, &self.update, Utc::now())
    }

    /// The sidebar layout: only the main screen has details to show.
    pub(super) fn wide(&self) -> bool {
        self.prefs.details_open && self.screen() == Screen::Main
    }

    pub(super) fn screen(&self) -> Screen {
        if self.sign_in.is_some() {
            Screen::Waiting
        } else if self.state == NodeState::SignedOut {
            Screen::SignIn
        } else if !self.prefs.onboarding_done {
            Screen::Mode
        } else {
            Screen::Main
        }
    }

    pub(super) fn sync_tray(&mut self) {
        let status = self.status();
        let model = TrayModel {
            state: status.tray,
            node_on: status.switch_on,
            can_toggle: status.switch_enabled,
        };

        if self.tray_model.as_ref() != Some(&model) {
            if let Some(tray) = &self.tray {
                tray.update(&model);
            }

            self.tray_model = Some(model);
        }
    }

    fn focus_step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        cx.set_global(KeyboardFocus(true));

        if forward {
            window.focus_next();
        } else {
            window.focus_prev();
        }

        cx.notify();
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let status = self.status();

        self.sync_tray();

        {
            let mut decor = self.decor.borrow_mut();

            decor.clear();
            decor.animate = self.animating(window) && self.screen() == Screen::Main;
        }

        let body = match self.screen() {
            Screen::SignIn => self.render_sign_in(&theme, window, cx).into_any_element(),
            Screen::Waiting => self.render_waiting(&theme, window, cx).into_any_element(),
            Screen::Mode => self.render_mode(&theme, window, cx).into_any_element(),
            Screen::Main if self.prefs.details_open => div()
                .flex()
                .size_full()
                .child(self.render_sidebar(&status, &theme, window, cx))
                .child(self.render_content(&status, &theme, window, cx))
                .into_any_element(),
            Screen::Main => div()
                .flex()
                .size_full()
                .child(self.render_left(&status, &theme, window, cx))
                .into_any_element(),
        };
        let content = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(body)
            .when(self.menu_open, |this| this.child(self.render_menu(&theme, window, cx)))
            .when(self.about_open, |this| {
                this.child(self.render_about(&theme, window, cx))
            })
            .when(self.lan_warning_open, |this| {
                this.child(self.render_lan_warning(&theme, window, cx))
            })
            .when(self.close_hint, |this| {
                this.child(self.render_close_hint(&theme, window, cx))
            });

        div()
            .id("root")
            .flex()
            .flex_col()
            .size_full()
            .text_color(theme.text)
            .font_family(fonts::SANS)
            .text_size(TEXT_BODY)
            .line_height(LEADING_BODY)
            .font_weight(FontWeight::NORMAL)
            .on_action(cx.listener(|this, _: &FocusNext, window, cx| this.focus_step(true, window, cx)))
            .on_action(cx.listener(|this, _: &FocusPrevious, window, cx| this.focus_step(false, window, cx)))
            .capture_any_mouse_down(|_, _, cx| {
                if cx.global::<KeyboardFocus>().0 {
                    cx.set_global(KeyboardFocus(false));
                }
            })
            .child(content)
    }
}
