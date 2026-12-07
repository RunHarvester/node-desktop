//! What the controls do. Core calls run on tokio through the controller; results come back to the view.

use std::time::Duration;

use gpui::{ClipboardItem, Context, Window, prelude::*, px, size};
use rh_node_core::{Limits, NodeState};
use tokio::sync::oneshot;

use super::{
    app::{AppView, SignIn},
    text_input::{TextInput, TextInputEvent},
};
use crate::{autostart, prefs::Section, strings as s, update_status::UpdateCommand, view_model::status::StatusAction};

const PAUSE_FOR: Duration = Duration::from_secs(60 * 60);
const PROXY_PROFILES_PATH: &str = "/proxy-profiles";

impl AppView {
    fn save_prefs(&self) {
        self.prefs.save(&self.data_dir);
    }

    pub(super) fn toggle_node(&mut self, cx: &mut Context<Self>) {
        if !self.status().switch_enabled {
            return;
        }

        self.prefs.node_enabled = !self.prefs.node_enabled;
        self.save_prefs();

        if self.prefs.node_enabled {
            self.controller.start();
        } else {
            self.controller.stop();
        }

        self.sync_tray();
        cx.notify();
    }

    pub(super) fn pause_for_hour(&self) {
        self.controller.node.pause_for(PAUSE_FOR);
    }

    pub(super) fn run_action(&mut self, action: StatusAction, cx: &mut Context<Self>) {
        match action {
            StatusAction::ResumeNow => self.controller.node.resume(),
            StatusAction::RetryNow => self.controller.restart(),
            StatusAction::SignInAgain => self.start_sign_in(cx),
            StatusAction::TurnOn => {
                self.prefs.node_enabled = true;
                self.save_prefs();
                self.controller.restart();
            }
        }

        cx.notify();
    }

    pub(super) fn start_sign_in(&mut self, cx: &mut Context<Self>) {
        let (url_tx, url_rx) = oneshot::channel::<String>();
        let task = self.controller.spawn(|node| async move {
            node.sign_in_with_browser(move |url| {
                let _ = url_tx.send(url.to_owned());
            })
            .await
        });

        self.sign_in_error = None;
        self.sign_in = Some(SignIn {
            url: None,
            copied: false,
            task: task.abort_handle(),
        });

        cx.spawn(async move |this, cx| {
            if let Ok(url) = url_rx.await {
                let _ = this.update(cx, |view, cx| {
                    if let Some(sign_in) = &mut view.sign_in {
                        sign_in.url = Some(url);
                        cx.notify();
                    }
                });
            }

            let result = task.await;

            let _ = this.update(cx, |view, cx| {
                view.sign_in = None;

                match result {
                    Ok(Ok(())) => view.on_signed_in(),
                    Ok(Err(error)) => view.sign_in_error = Some(s::sign_in_failed(&error.to_string())),
                    Err(cancelled) if cancelled.is_cancelled() => {}
                    Err(error) => view.sign_in_error = Some(s::sign_in_failed(&error.to_string())),
                }

                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Private mode works right after sign-in; the mode step only explains it.
    fn on_signed_in(&mut self) {
        self.prefs.node_enabled = true;
        self.save_prefs();
        self.controller.restart();
    }

    pub(super) fn cancel_sign_in(&mut self, cx: &mut Context<Self>) {
        if let Some(sign_in) = self.sign_in.take() {
            sign_in.task.abort();
        }

        cx.notify();
    }

    pub(super) fn copy_sign_in_link(&mut self, cx: &mut Context<Self>) {
        if let Some(sign_in) = &mut self.sign_in
            && let Some(url) = &sign_in.url
        {
            cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
            sign_in.copied = true;
            cx.notify();
        }
    }

    pub(super) fn finish_onboarding(&mut self, cx: &mut Context<Self>) {
        if self.offer_autostart {
            self.set_autostart(true);
        }

        self.prefs.onboarding_done = true;
        self.save_prefs();
        cx.notify();
    }

    pub(super) fn set_autostart(&mut self, enabled: bool) {
        if let Err(error) = autostart::set_enabled(enabled) {
            tracing::warn!(%error, "could not change launch at login");
            return;
        }

        if let Err(error) = self.controller.node.set_autostart(enabled) {
            tracing::warn!(%error, "could not save the launch-at-login setting");
        }

        self.settings = self.controller.node.settings();
    }

    pub(super) fn set_auto_update(&mut self, enabled: bool) {
        if let Err(error) = self.controller.node.set_install_updates_automatically(enabled) {
            tracing::warn!(%error, "could not save the update setting");
        }

        self.settings = self.controller.node.settings();
    }

    pub(super) fn send_update_command(&self, command: UpdateCommand) {
        let _ = self.update_commands.send(command);
    }

    pub(super) fn open_site(&self, cx: &mut Context<Self>) {
        cx.open_url(s::ABOUT_WEBSITE_URL);
    }

    pub(super) fn toggle_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.prefs.details_open = !self.prefs.details_open;
        self.save_prefs();
        self.resize_for_details(window);
        cx.notify();
    }

    pub(super) fn open_details(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        if !self.prefs.details_open {
            self.toggle_details(window, cx);
        }

        self.select_section(section, cx);
    }

    /// GPUI has no maximum window size, so a compact window dragged wider snaps back: the column is not meant to
    /// stretch, and the details are one click away.
    pub(super) fn clamp_compact_width(&self, window: &mut Window) {
        let size_now = window.viewport_size();

        if !self.prefs.details_open && size_now.width > px(super::COMPACT_MAX_WIDTH) {
            window.resize(size(px(super::COMPACT_MAX_WIDTH), size_now.height));
        }
    }

    /// Widens the window for the details, free to grow or maximise, or narrows it back to the main column, whose
    /// edges stop at the compact limit.
    pub(super) fn resize_for_details(&self, window: &mut Window) {
        if self.prefs.details_open {
            // Below this the sidebar squeezes the content into a column too thin for its cards.
            crate::window_limits::set_min(Some(size(px(super::DETAILS_MIN_WIDTH), px(super::DETAILS_MIN_HEIGHT))));
            crate::window_limits::set_max(window, None, false);
            window.resize(size(px(super::DETAILS_WIDTH), px(super::DETAILS_HEIGHT)));
            return;
        }

        // A maximised window ignores the new size, so the compact column would stay screen-high in the corner.
        crate::window_visibility::unmaximize(window);

        // The compact window is pinned to its own size: no resizing, no maximising.
        let fixed = size(super::left_pane::PANE_WIDTH, px(super::COMPACT_HEIGHT));

        crate::window_limits::set_min(None);
        crate::window_limits::set_max(window, Some(fixed), true);
        window.resize(fixed);
    }

    /// Asks over this computer's own connection what websites see; a failure leaves the last known value.
    pub(super) fn refresh_exit(&mut self, cx: &mut Context<Self>) {
        let task = self.controller.spawn(|_| rh_node_core::exit_address());

        cx.spawn(async move |this, cx| match task.await {
            Ok(Ok(exit)) => {
                let _ = this.update(cx, |this, cx| {
                    this.exit = Some(exit);
                    cx.notify();
                });
            }
            Ok(Err(error)) => tracing::debug!(%error, "could not learn the exit address"),
            Err(error) => tracing::debug!(%error, "exit address task failed"),
        })
        .detach();
    }

    pub(super) fn open_proxy_profiles(&self, cx: &mut Context<Self>) {
        let site = self.controller.node.config().site_url.trim_end_matches('/');

        cx.open_url(&format!("{site}{PROXY_PROFILES_PATH}"));
    }

    pub(super) fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.menu_open = false;
        self.controller.stop();

        let task = self.controller.spawn(|node| async move { node.sign_out().await });

        cx.spawn(async move |_, _| {
            if let Ok(Err(error)) = task.await {
                tracing::warn!(%error, "sign-out did not finish cleanly");
            }
        })
        .detach();
        cx.notify();
    }

    /// The window goes first so the short wait for the core to save its counters is never visible.
    pub(super) fn quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hide_window(window, cx);
        self.controller.shutdown();
        cx.quit();
    }

    pub(super) fn dismiss_close_hint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_hint = false;
        self.prefs.close_hint_shown = true;
        self.save_prefs();
        self.hide_window(window, cx);
        cx.notify();
    }

    pub(super) fn select_section(&mut self, section: Section, cx: &mut Context<Self>) {
        self.prefs.section = section;
        self.save_prefs();

        if section == Section::Access && self.access.entries.is_none() {
            self.load_access(cx);
        }

        cx.notify();
    }

    pub(super) fn edit_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.node_name();
        let field = cx.new(|cx| TextInput::new(s::NODE_NAME_PLACEHOLDER, &current, cx));

        cx.subscribe(&field, |this, _, event, cx| match event {
            TextInputEvent::Submit => {
                this.commit_name(cx);
            }
            TextInputEvent::Cancel => {
                this.name_field = None;
                cx.notify();
            }
        })
        .detach();
        field.read(cx).focus(window);
        self.name_field = Some(field);
        cx.notify();
    }

    pub(super) fn commit_name(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.name_field.take() else {
            return;
        };
        let name = field.read(cx).text().trim().to_owned();

        if !name.is_empty() && name != self.node_name() {
            self.rename(name, cx);
        }

        cx.notify();
    }

    pub(super) fn node_name(&self) -> String {
        self.settings
            .node_name
            .clone()
            .unwrap_or_else(rh_node_core::computer_name)
    }

    fn rename(&mut self, name: String, cx: &mut Context<Self>) {
        self.settings.node_name = Some(name.clone());

        let task = self.controller.spawn(|node| async move { node.rename(&name).await });

        cx.spawn(async move |_, _| {
            if let Ok(Err(error)) = task.await {
                tracing::warn!(%error, "the new node name is saved locally but not on the server yet");
            }
        })
        .detach();
    }

    pub(super) fn update_limits(&mut self, change: impl FnOnce(&mut Limits), cx: &mut Context<Self>) {
        let mut limits = self.settings.limits.clone();

        change(&mut limits);

        match self.controller.node.set_limits(limits) {
            Ok(()) => self.limits_error = None,
            Err(error) => self.limits_error = Some(s::limits_failed(&error.to_string())),
        }

        self.settings = self.controller.node.settings();
        cx.notify();
    }

    pub(super) fn is_signed_out(&self) -> bool {
        matches!(self.state, NodeState::SignedOut)
    }
}
