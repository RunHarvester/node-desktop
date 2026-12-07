//! The main column, and the whole window until the owner opens the details: account, state with one action, the
//! route, what websites see, the facts an owner checks and today's traffic in words. In the wide window the same
//! cards are the Home section, laid out as a grid over the whole content width: the state and the route on top, the
//! facts and today's traffic side by side below (one under the other when the room is narrow); the account then
//! lives in the sidebar.

use std::time::{Duration, Instant};

use chrono::{Local, Timelike as _};
use gpui::{
    Animation, AnimationExt as _, Context, Div, ElementId, FontWeight, Pixels, Rgba, Stateful, Window, div, prelude::*,
    px,
};

use super::{
    app::AppView,
    content::CONTENT_PADDING,
    controls::{Button, IconButton},
    motion::{self, Hover},
    orb::{render_route, status_dot},
    sidebar::SIDEBAR_WIDTH,
    tooltip, widgets,
};
use crate::{
    icons::Icon,
    prefs::Section,
    strings as s,
    theme::{RADIUS_BADGE, RADIUS_CONTROL, TEXT_BODY, TEXT_LABEL, TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::{
        format::{format_ago, format_bytes, format_duration, format_megabits},
        initials,
        limits::limits_summary,
        status::StatusView,
    },
};

pub const PANE_WIDTH: Pixels = px(320.);
/// Each of the two cards under the status needs this much; with less room in total they stack.
const HOME_COLUMN_MIN: Pixels = px(250.);
const PANE_PADDING: Pixels = px(12.);
const CARD_PADDING: Pixels = px(14.);
const CARD_EDGE: Pixels = px(2.);
/// Room for the e-mail and the node name beside the avatar and the menu button; longer text ends in an ellipsis.
const ACCOUNT_TEXT_WIDTH: Pixels = px(204.);
const STATUS_TITLE: Pixels = px(18.);
const STATUS_ENTRY: Duration = Duration::from_millis(220);
const ENTRY_SHIFT: f32 = 4.;
const NAME_ICON: Pixels = px(14.);
/// `gap_1p5` between the icons and the name.
const NAME_GAP: Pixels = px(6.);
const FACT_ROW_HEIGHT: Pixels = px(26.);
const ROW_INSET: f32 = 6.;
const SECS_PER_HOUR: u64 = 3_600;
const CLOCK_FORMAT: &str = "%H:%M";

/// What is left of a card of `width` for the route: its padding and edge.
fn card_inner(width: Pixels) -> Pixels {
    width - CARD_PADDING * 2. - CARD_EDGE
}

impl AppView {
    /// The compact window: the main column in a scroll container.
    pub(super) fn render_left(
        &self,
        status: &StatusView,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .flex()
            .flex_col()
            .h_full()
            .flex_1()
            .min_w_0()
            .id("left-pane")
            .overflow_y_scroll()
            .child(self.compact_column(status, theme, window, cx))
    }

    /// The Home section of the wide window: a grid over the whole width of the content, which the section area
    /// scrolls.
    pub(super) fn render_home(
        &self,
        status: &StatusView,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let width = window.viewport_size().width - SIDEBAR_WIDTH - CONTENT_PADDING * 2.;
        let side_by_side = width >= HOME_COLUMN_MIN * 2. + CONTENT_PADDING;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.status_card(status, card_inner(width), theme, window, cx))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .when(!side_by_side, |this| this.flex_col())
                    .child(
                        widgets::glass(theme)
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .p(CARD_PADDING)
                            .child(self.render_facts(status, theme, window, cx).flex_none()),
                    )
                    .child(
                        widgets::glass(theme)
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .p(CARD_PADDING)
                            .child(self.render_traffic(status, theme).flex_none()),
                    ),
            )
    }

    /// The compact window's column: the banner, the account and the details button, which the wide window keeps in
    /// its content area and sidebar, around the two cards.
    fn compact_column(&self, status: &StatusView, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        // A scroll container lets flex children shrink below their content; this column does not.
        div()
            .w_full()
            .flex()
            .flex_col()
            .p(PANE_PADDING)
            .gap_3()
            .children(self.render_banner(theme, window, cx))
            .child(
                self.render_account(ACCOUNT_TEXT_WIDTH, theme.sunken, theme, window, cx)
                    .flex_none()
                    .px_1(),
            )
            .child(self.status_card(status, card_inner(PANE_WIDTH - PANE_PADDING * 2.), theme, window, cx))
            .child(
                widgets::glass(theme)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p(CARD_PADDING)
                    .child(self.render_facts(status, theme, window, cx).flex_none())
                    .child(widgets::divider(theme))
                    .child(self.render_traffic(status, theme).flex_none()),
            )
            .child(self.render_details_toggle(cx).flex_none())
    }

    /// The state with its actions, and the route under it; `inner` is the room the route has.
    fn status_card(
        &self,
        status: &StatusView,
        inner: Pixels,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        widgets::glass(theme)
            .flex()
            .flex_col()
            .gap_4()
            .p(CARD_PADDING)
            .child(self.render_status(status, inner, theme, window, cx).flex_none())
            .child(render_route(status, Some(&self.decor), inner, theme).flex_none())
    }

    /// `text_width` is the room for the e-mail and the node name beside the avatar and the menu button; the avatar is
    /// `avatar_bg` on whatever the row lies on.
    pub(super) fn render_account(
        &self,
        text_width: Pixels,
        avatar_bg: Rgba,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let email = self.account.as_ref().map(|account| account.email.clone());
        let who = email.clone().unwrap_or_else(|| s::ACCOUNT_UNKNOWN.to_owned());
        let name_row = match &self.name_field {
            Some(field) => div()
                .flex()
                .mt_1()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| this.commit_name(cx)))
                .child(field.clone())
                .into_any_element(),
            None => {
                let hover = Hover::new("node-name", motion::FAST, window, cx);
                let colour = motion::mix(theme.text_2, theme.text, hover.t);

                div()
                    .id("node-name")
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .py_0p5()
                    .rounded(RADIUS_BADGE)
                    .text_size(TEXT_TECHNICAL)
                    .text_color(colour)
                    .cursor_pointer()
                    .on_hover(hover.listener())
                    .on_click(cx.listener(|this, _, window, cx| this.edit_name(window, cx)))
                    .child(widgets::icon(Icon::Monitor, NAME_ICON, colour))
                    .child(widgets::ellipsize(
                        &self.node_name(),
                        FontWeight::NORMAL,
                        TEXT_TECHNICAL,
                        text_width - NAME_ICON * 2. - NAME_GAP * 2.,
                        window,
                    ))
                    .child(widgets::icon(Icon::Edit, NAME_ICON, colour).opacity(0.5 + 0.5 * hover.t))
                    .into_any_element()
            }
        };

        div()
            .flex()
            .items_center()
            .gap_2p5()
            .child(widgets::avatar(
                initials(email.as_deref().unwrap_or(&self.node_name())),
                theme.text_2,
                avatar_bg,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(text_width)
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(widgets::ellipsize(
                        &who,
                        FontWeight::SEMIBOLD,
                        TEXT_BODY,
                        text_width,
                        window,
                    )))
                    .child(name_row),
            )
            .child(
                IconButton::new("app-menu", Icon::More)
                    .selected(self.menu_open)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.menu_open = !this.menu_open;
                        cx.notify();
                    })),
            )
    }

    /// The state in words and one control that says what it does; there is no second, icon-only switch.
    fn render_status(
        &self,
        status: &StatusView,
        inner: Pixels,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let entry_id = ElementId::Name(status.title.clone().into());
        // A pending action that turns the node back on (sign in, take it back) replaces "Start sharing".
        let toggle = (status.switch_enabled && (status.switch_on || status.action.is_none())).then(|| {
            let button = Button::new(
                "switch-action",
                if status.switch_on {
                    s::ACTION_TURN_OFF
                } else {
                    s::ACTION_TURN_ON
                },
            )
            .small()
            .on_click(cx.listener(|this, _, _, cx| this.toggle_node(cx)));

            if status.switch_on { button } else { button.primary() }
        });
        let block = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(STATUS_TITLE)
                    .font_weight(FontWeight::BOLD)
                    .child(status_dot(status.tone, &self.decor, self.animating(window), theme))
                    .child(status.title.clone()),
            )
            // A definite width: text measured against a percentage width is laid out as one line and runs off.
            .child(
                div()
                    .w_full()
                    .max_w(inner)
                    .text_size(TEXT_NOTE)
                    .text_color(theme.text_2)
                    .child(status.reason.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .mt_2()
                    .when_some(status.action, |this, action| {
                        this.child(
                            Button::new("status-action", action.label())
                                .small()
                                .primary()
                                .on_click(cx.listener(move |this, _, _, cx| this.run_action(action, cx))),
                        )
                    })
                    .children(toggle),
            );

        div().w_full().child(block.with_animation(
            entry_id,
            Animation::new(STATUS_ENTRY).with_easing(motion::ease_out),
            |block, t| block.opacity(t).mt(px(ENTRY_SHIFT * (1.0 - t))),
        ))
    }

    /// What an owner checks at a glance. Limits and access open their tab in the details.
    fn render_facts(&self, status: &StatusView, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let now = Instant::now();
        let exit = match (&self.exit, status.live) {
            (Some(exit), true) => exit_value(exit, theme),
            (None, true) => fact_value(s::FACT_CHECKING.to_owned(), theme.text),
            (_, false) => fact_value(s::FACT_NOT_SHARING.to_owned(), theme.text),
        };
        let sharing_for = match (status.live, self.online_since) {
            (true, Some(since)) => format_duration(now.saturating_duration_since(since).as_secs()),
            _ => s::FACT_NOT_SHARING.to_owned(),
        };
        let last_connection = match self.stats.last_session_at {
            Some(at) => {
                let ago = (Local::now().naive_local() - at).num_seconds().max(0) as u64;

                if ago < SECS_PER_HOUR {
                    format_ago(ago)
                } else {
                    s::at_clock(&at.format(CLOCK_FORMAT).to_string())
                }
            }
            // Stats saved before the time was recorded have connections but no time; say nothing rather than "none".
            None if self.stats.sessions_today > 0 => s::FACT_NOT_SHARING.to_owned(),
            None => s::FACT_NONE_TODAY.to_owned(),
        };
        let summary = limits_summary(&self.settings.limits);
        // No limit on a home connection is worth a second look, so it is not shown as a plain "None".
        let limits = if summary == s::LIMITS_NONE {
            fact_value(s::LIMITS_NOT_SET.to_owned(), theme.warn)
        } else {
            fact_value(summary, theme.text)
        };

        div()
            .flex()
            .flex_col()
            .child(with_tooltip(
                "fact-exit",
                fact_row(s::FACT_EXIT, exit, theme),
                s::FACT_EXIT_HINT,
            ))
            .child(fact_row(
                s::FACT_SHARING_FOR,
                fact_value(sharing_for, theme.text),
                theme,
            ))
            .child(fact_row(
                s::FACT_LAST_CONNECTION,
                fact_value(last_connection, theme.text),
                theme,
            ))
            .child(self.link_row(
                "fact-limits",
                s::FACT_LIMITS,
                limits,
                Section::Limits,
                theme,
                window,
                cx,
            ))
            .child(self.link_row(
                "fact-access",
                s::FACT_ACCESS,
                fact_value(s::MODE_ONLY_ME.to_owned(), theme.text),
                Section::Access,
                theme,
                window,
                cx,
            ))
            .child(with_tooltip(
                "fact-credits",
                fact_row(s::CREDITS_TITLE, soon_badge(theme), theme),
                s::CREDITS_PRIVATE_NOTE,
            ))
    }

    #[allow(clippy::too_many_arguments)]
    fn link_row(
        &self,
        id: &'static str,
        label: &'static str,
        value: Div,
        section: Section,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hover = Hover::new(id, motion::FAST, window, cx);

        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .h(FACT_ROW_HEIGHT)
            .mx(px(-ROW_INSET))
            .px(px(ROW_INSET))
            .rounded(RADIUS_CONTROL)
            .bg(motion::mix(Rgba { a: 0.0, ..theme.hover }, theme.hover, hover.t))
            .text_size(TEXT_NOTE)
            .cursor_pointer()
            .on_hover(hover.listener())
            .on_click(cx.listener(move |this, _, window, cx| this.open_details(section, window, cx)))
            .when(section == Section::Access, |this| {
                this.tooltip(tooltip::text(s::MODE_ONLY_ME_HINT.to_owned()))
            })
            .child(div().flex_none().text_color(theme.text_2).child(label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .min_w_0()
                    .child(value)
                    .child(widgets::icon(Icon::ChevronRight, px(12.), theme.text_3)),
            )
    }

    /// Today's traffic in words for the compact window; the charts are in the details.
    fn render_traffic(&self, status: &StatusView, theme: &Theme) -> Div {
        let stats = &self.stats;
        let (down, up) = if status.live {
            (stats.speed_down_bytes_per_sec, stats.speed_up_bytes_per_sec)
        } else {
            (0, 0)
        };
        let hour = Local::now().hour() as usize;
        let this_hour = stats.hourly_bytes.get(hour).copied().unwrap_or(0);

        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(widgets::label(s::TRAFFIC_TITLE, theme))
            .child(fact_row(
                s::TRAFFIC_SPEED,
                fact_value(s::speed_pair(&format_megabits(down), &format_megabits(up)), theme.text),
                theme,
            ))
            .child(fact_row(
                s::TRAFFIC_TODAY,
                fact_value(format_bytes(stats.bytes_today()), theme.text),
                theme,
            ))
            .child(fact_row(
                s::TRAFFIC_THIS_HOUR,
                fact_value(format_bytes(this_hour), theme.text),
                theme,
            ))
            .child(fact_row(
                s::TRAFFIC_CONNECTIONS,
                fact_value(s::connections(stats.active_sessions, stats.sessions_today), theme.text),
                theme,
            ))
    }

    pub(super) fn render_details_toggle(&self, cx: &mut Context<Self>) -> Div {
        let open = self.prefs.details_open;

        div().w_full().flex().flex_col().child(
            Button::new("details", if open { s::DETAILS_HIDE } else { s::DETAILS_SHOW })
                .small()
                .full_width()
                .icon(if open { Icon::ChevronLeft } else { Icon::ChevronRight })
                .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx))),
        )
    }
}

fn with_tooltip(id: &'static str, row: Div, text: &'static str) -> Stateful<Div> {
    row.id(id).tooltip(tooltip::text(text.to_owned()))
}

fn fact_row(label: &'static str, value: impl IntoElement, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .h(FACT_ROW_HEIGHT)
        .text_size(TEXT_NOTE)
        .child(div().flex_none().text_color(theme.text_2).child(label))
        .child(value)
}

fn fact_value(text: String, colour: Rgba) -> Div {
    div().min_w_0().truncate().text_color(colour).child(text)
}

/// "203.0.113.42 · [flag] DE": the flag stands before the code, and a code without a flag is shown without one.
fn exit_value(exit: &rh_node_core::ExitAddress, theme: &Theme) -> Div {
    let country = exit.country.as_deref().filter(|code| !code.is_empty());

    div()
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .text_color(theme.text)
        .child(div().min_w_0().truncate().child(if country.is_some() {
            format!("{} ·", exit.ip)
        } else {
            exit.ip.clone()
        }))
        .when_some(country, |this, code| {
            this.children(widgets::flag(code, theme))
                .child(div().flex_none().child(code.to_owned()))
        })
}

fn soon_badge(theme: &Theme) -> Div {
    div()
        .px_1p5()
        .rounded(RADIUS_BADGE)
        .border_1()
        .border_color(theme.border_strong)
        .text_size(TEXT_LABEL)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_3)
        .child(s::SOON)
}
