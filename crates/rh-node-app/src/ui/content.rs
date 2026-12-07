//! The wide window's content: the header with the chosen section's title, the update banner and the section itself,
//! stretched over the whole width right of the sidebar with even margins. Sections fade in as they are chosen.

use gpui::{Animation, AnimationExt as _, Context, Div, ElementId, FontWeight, Pixels, Window, div, prelude::*, px};
use rh_node_core::NodeState;

use super::{
    app::AppView,
    controls::Button,
    motion,
    sidebar::section_title,
    titlebar,
    widgets::{self, ICON_SIZE},
};
use crate::{
    icons::Icon,
    prefs::Section,
    strings as s,
    theme::{RADIUS_CARD, TEXT_BODY, TEXT_NOTE, Theme},
    update_status::UpdateCommand,
    view_model::status::{StatusView, update_banner},
};

/// The margin around every section, and the gap between its cards.
pub const CONTENT_PADDING: Pixels = px(16.);
const ENTRY_SHIFT: f32 = 4.;

impl AppView {
    pub(super) fn render_content(
        &self,
        status: &StatusView,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let section = self.prefs.section;
        let body = match section {
            Section::Home => self.render_home(status, theme, window, cx).into_any_element(),
            Section::Activity => self.render_activity(status, theme, window, cx).into_any_element(),
            Section::Access => self.render_access(theme, window, cx).into_any_element(),
            Section::Limits => self.render_limits(theme, window, cx).into_any_element(),
        };
        let entry = ElementId::named_usize("panel", section as usize);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.render_header(theme, window))
            .children(
                self.render_banner(theme, window, cx)
                    .map(|banner| div().px(CONTENT_PADDING).pt(CONTENT_PADDING).child(banner)),
            )
            .child(
                div().id("panel").flex_1().overflow_y_scroll().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p(CONTENT_PADDING)
                        .child(body)
                        .with_animation(
                            entry,
                            Animation::new(motion::PANEL).with_easing(motion::ease_out),
                            |this, t| this.opacity(t).mt(px(ENTRY_SHIFT * (1.0 - t))),
                        ),
                ),
            )
    }

    /// The bar over the content: the title of the section on its own plate, parted from the content by a hairline.
    /// The window's buttons and drag area are laid over it by the window root.
    fn render_header(&self, theme: &Theme, window: &Window) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(titlebar::strip_height(window))
            .px(CONTENT_PADDING)
            .bg(theme.sunken)
            .border_b_1()
            .border_color(theme.divider)
            .text_size(TEXT_BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .child(section_title(self.prefs.section))
    }

    pub(super) fn render_banner(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let banner = update_banner(&self.update, self.state == NodeState::UpdateRequired)?;
        let (fg, bg, glyph) = if banner.failed {
            (theme.text_2, theme.sunken, Icon::Info)
        } else {
            (theme.info, theme.info_bg, Icon::Update)
        };

        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_2p5()
                .px_3()
                .py_2p5()
                .rounded(RADIUS_CARD)
                .bg(bg)
                .border_1()
                .border_color(theme.border)
                .text_color(fg)
                .text_size(TEXT_NOTE)
                .font_weight(if banner.failed {
                    FontWeight::NORMAL
                } else {
                    FontWeight::SEMIBOLD
                })
                .child(widgets::icon(glyph, ICON_SIZE, fg))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(banner.text.clone())
                        .when_some(banner.progress, |this, progress| {
                            this.child(div().mt_1p5().child(widgets::meter(
                                "update-progress",
                                progress,
                                theme.info,
                                theme,
                                window,
                                cx,
                            )))
                        }),
                )
                .when(banner.download, |this| {
                    this.child(
                        Button::new("update-download", s::UPDATE_DOWNLOAD)
                            .small()
                            .icon(Icon::External)
                            .on_click(cx.listener(|this, _, _, cx| this.open_site(cx))),
                    )
                })
                .when(banner.restart, |this| {
                    this.child(
                        Button::new("restart-now", s::RESTART_NOW)
                            .small()
                            .icon(Icon::Refresh)
                            .on_click(cx.listener(|this, _, _, _| this.send_update_command(UpdateCommand::RestartNow))),
                    )
                }),
        )
    }
}
