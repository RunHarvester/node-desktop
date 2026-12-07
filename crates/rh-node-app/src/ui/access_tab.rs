//! Access tab: who the node is shared with. The list is read-only here: a stolen node token must not be able to
//! share the owner's IP, so invites and removals happen on the website.

use gpui::{Context, Div, FontWeight, Pixels, Window, div, prelude::*, px};
use rh_node_core::{AccessEntry, AccessStatus};

use super::{
    app::{AppView, Notice},
    controls::Button,
    widgets::{self, Tone},
};
use crate::{
    fonts,
    icons::Icon,
    strings as s,
    theme::{TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::{access_label, initials},
};

const SHARING_PATH: &str = "/nodes";
/// The owner's e-mail in the list: the content column less the avatar and the badge.
const OWNER_EMAIL_WIDTH: Pixels = px(420.);

impl AppView {
    pub(super) fn load_access(&mut self, cx: &mut Context<Self>) {
        if self.is_signed_out() {
            return;
        }

        self.access.loading = true;

        let task = self.controller.spawn(|node| async move { node.list_access().await });

        cx.spawn(async move |this, cx| {
            let result = task.await;

            let _ = this.update(cx, |view, cx| {
                view.access.loading = false;

                let failure = match result {
                    Ok(Ok(entries)) => {
                        view.access.entries = Some(entries);
                        None
                    }
                    Ok(Err(error)) => Some(error.to_string()),
                    Err(error) => Some(error.to_string()),
                };

                view.access.notice = failure.map(|text| Notice {
                    title: Some(s::ACCESS_LOAD_FAILED),
                    text,
                    is_error: true,
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn open_sharing(&self, cx: &mut Context<Self>) {
        let site = self.controller.node.config().site_url.trim_end_matches('/');

        cx.open_url(&format!("{site}{SHARING_PATH}"));
    }

    pub(super) fn render_access(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let email = self.account.as_ref().map(|account| account.email.clone());
        let owner =
            widgets::row("access-owner", theme, window, cx)
                .child(widgets::avatar(
                    initials(email.as_deref().unwrap_or(s::ACCESS_YOU)),
                    theme.accent,
                    theme.brand_soft,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(s::ACCESS_YOU)
                        .when_some(email, |this, email| {
                            this.child(div().text_size(TEXT_TECHNICAL).text_color(theme.text_2).child(
                                widgets::ellipsize(
                                    &email,
                                    FontWeight::NORMAL,
                                    TEXT_TECHNICAL,
                                    OWNER_EMAIL_WIDTH,
                                    window,
                                ),
                            ))
                        }),
                )
                .child(widgets::badge(
                    s::ACCESS_OWNER,
                    Some(Icon::Shield),
                    theme.ok,
                    theme.ok_bg,
                ));

        let mut list = widgets::panel(s::ACCESS_TITLE, s::ACCESS_NOTE, theme).child(owner);

        list = match (&self.access.entries, self.access.loading) {
            _ if self.is_signed_out() => list.child(placeholder(s::ACCESS_OFFLINE, theme)),
            (Some(entries), _) if entries.is_empty() => list.child(placeholder(s::ACCESS_EMPTY, theme)),
            (Some(entries), _) => {
                for entry in entries {
                    list = list.child(render_entry(entry, theme, window, cx));
                }

                list
            }
            (None, true) => list.child(placeholder(s::ACCESS_LOADING, theme)),
            (None, false) => list,
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .text_size(TEXT_NOTE)
                            .text_color(theme.text_2)
                            .child(s::ACCESS_MANAGE_HINT),
                    )
                    .child(
                        Button::new("manage-sharing", s::ACCESS_MANAGE)
                            .primary()
                            .icon(Icon::External)
                            .on_click(cx.listener(|this, _, _, cx| this.open_sharing(cx))),
                    ),
            )
            .when_some(self.access.notice.clone(), |this, notice| {
                let tone = if notice.is_error { Tone::Warn } else { Tone::Info };

                this.child(widgets::note(notice.title, notice.text, tone, theme))
            })
    }
}

fn render_entry(entry: &AccessEntry, theme: &Theme, window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
    let pending = entry.status == AccessStatus::Pending;
    let label = access_label(entry.email_masked.as_deref(), entry.user_id, pending);
    let badge = if pending {
        widgets::badge(s::ACCESS_PENDING, Some(Icon::Clock), theme.warn, theme.warn_bg)
    } else {
        widgets::badge(s::ACCESS_ACTIVE, Some(Icon::Check), theme.ok, theme.ok_bg)
    };

    widgets::row(("access-row", entry.user_id as usize), theme, window, cx)
        .child(widgets::avatar(initials(&label), theme.info, theme.info_bg))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(label))
                .when(!pending, |this| {
                    this.child(
                        div()
                            .font_family(fonts::MONO)
                            .text_size(TEXT_TECHNICAL)
                            .text_color(theme.text_2)
                            .child(s::access_id(entry.user_id)),
                    )
                }),
        )
        .child(badge)
}

fn placeholder(text: &str, theme: &Theme) -> Div {
    div()
        .flex()
        .justify_center()
        .px_4()
        .py_4()
        .border_t_1()
        .border_color(theme.divider)
        .text_size(TEXT_NOTE)
        .text_color(theme.text_3)
        .child(text.to_owned())
}
