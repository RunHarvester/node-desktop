//! First run: sign in through the browser, then the mode step with the autostart offer. Consent for the
//! participant network will be a third step once that mode exists.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, Div, FontWeight, Pixels, Transformation, Window, div, percentage,
    prelude::*, px,
};

use super::{
    app::AppView,
    controls::{Button, Toggle},
    motion,
    orb::render_route,
    widgets::{self, ICON_SIZE, Tone},
};
use crate::{
    icons::Icon,
    strings as s,
    theme::{RADIUS_CARD, TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::status::{Motion, StatusView, Tone as StatusTone},
};

const STEPS: usize = 2;
const LOGO_TILE: Pixels = px(80.);
const ARC_SIZE: Pixels = px(116.);
const ORB_SIZE: Pixels = px(128.);
const SPIN_PERIOD: Duration = Duration::from_millis(1100);
const CONTENT_WIDTH: Pixels = px(440.);
const ROUTE_WIDTH: Pixels = px(280.);
const TITLE_SIZE: Pixels = px(24.);
const STEP_BAR: (Pixels, Pixels) = (px(20.), px(3.));
const ENTRY_SHIFT: f32 = 4.;

impl AppView {
    pub(super) fn render_sign_in(
        &self,
        theme: &Theme,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let route = StatusView {
            title: String::new(),
            reason: String::new(),
            tone: StatusTone::Live,
            motion: Motion::Pulse,
            switch_on: true,
            switch_enabled: true,
            live: true,
            action: None,
            tray: String::new(),
        };

        let screen = screen()
            .child(logo_orb(false, theme))
            .child(title(s::SIGN_IN_TITLE))
            .child(paragraph(s::SIGN_IN_TEXT, theme))
            .child(render_route(&route, None, ROUTE_WIDTH, theme))
            .child(
                Button::new("sign-in", s::SIGN_IN_BUTTON)
                    .primary()
                    .icon(Icon::External)
                    .on_click(cx.listener(|this, _, _, cx| this.start_sign_in(cx))),
            )
            .when_some(self.sign_in_error.clone(), |this, error| {
                this.child(div().w_full().max_w(CONTENT_WIDTH).text_left().child(widgets::note(
                    None,
                    error,
                    Tone::Warn,
                    theme,
                )))
            })
            .child(steps(1, theme));

        entered("sign-in-screen", screen)
    }

    pub(super) fn render_waiting(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let copied = self.sign_in.as_ref().is_some_and(|sign_in| sign_in.copied);
        let has_url = self.sign_in.as_ref().is_some_and(|sign_in| sign_in.url.is_some());

        let screen = screen()
            .child(logo_orb(self.animating(window), theme))
            .child(title(s::SIGN_IN_WAITING))
            .child(paragraph(s::SIGN_IN_WAITING_TEXT, theme))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("cancel-sign-in", s::SIGN_IN_CANCEL)
                            .on_click(cx.listener(|this, _, _, cx| this.cancel_sign_in(cx))),
                    )
                    .when(has_url, |this| {
                        let (text, glyph) = if copied {
                            (s::SIGN_IN_LINK_COPIED, Icon::Check)
                        } else {
                            (s::SIGN_IN_COPY_LINK, Icon::Copy)
                        };

                        this.child(
                            Button::new("copy-link", text)
                                .icon(glyph)
                                .on_click(cx.listener(|this, _, _, cx| this.copy_sign_in_link(cx))),
                        )
                    }),
            )
            .child(steps(1, theme));

        entered("waiting-screen", screen)
    }

    pub(super) fn render_mode(&self, theme: &Theme, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let option = |glyph: Icon, name: &str, text: &str, selected: bool| {
            let fg = if selected { theme.text } else { theme.text_off };

            div()
                .flex()
                .gap_3()
                .p_3()
                .rounded(RADIUS_CARD)
                .border_1()
                .border_color(if selected { theme.brand } else { theme.border })
                .bg(if selected { theme.brand_soft } else { theme.sunken })
                .text_color(fg)
                .text_left()
                .when(!selected, |this| this.cursor_not_allowed())
                .child(div().pt(px(2.)).child(widgets::icon(
                    glyph,
                    ICON_SIZE,
                    if selected { theme.accent } else { fg },
                )))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(name.to_owned()))
                        .child(
                            div()
                                .text_size(TEXT_NOTE)
                                .text_color(if selected { theme.text_2 } else { fg })
                                .child(text.to_owned()),
                        ),
                )
                .when(selected, |this| {
                    this.child(widgets::icon(Icon::Check, ICON_SIZE, theme.accent))
                })
        };

        let screen = screen().child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .w_full()
                .max_w(CONTENT_WIDTH)
                .min_w_0()
                .text_left()
                .child(steps(2, theme))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(title(s::MODE_TITLE))
                        .child(paragraph(s::MODE_TEXT, theme)),
                )
                .child(option(Icon::Lock, s::MODE_ONLY_ME, s::MODE_ONLY_ME_TEXT, true))
                .child(option(
                    Icon::Globe,
                    s::MODE_PARTICIPANTS,
                    s::MODE_PARTICIPANTS_TEXT,
                    false,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            Toggle::new("offer-autostart", self.offer_autostart).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.offer_autostart = !this.offer_autostart;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(TEXT_NOTE)
                                .text_color(theme.text_2)
                                .child(s::AUTOSTART_OFFER),
                        ),
                )
                .child(
                    div().flex().justify_end().child(
                        Button::new("continue", s::CONTINUE)
                            .primary()
                            .icon(Icon::Check)
                            .on_click(cx.listener(|this, _, _, cx| this.finish_onboarding(cx))),
                    ),
                ),
        );

        entered("mode-screen", screen)
    }
}

fn screen() -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .size_full()
        .px_5()
        .py_8()
        .text_center()
}

fn entered(id: &'static str, screen: Div) -> impl IntoElement {
    screen.with_animation(
        id,
        Animation::new(motion::PANEL).with_easing(motion::ease_out),
        |this, t| this.opacity(t).pt(px(ENTRY_SHIFT * (1.0 - t))),
    )
}

fn title(text: &str) -> Div {
    div()
        .text_size(TITLE_SIZE)
        .line_height(px(32.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_owned())
}

fn paragraph(text: &str, theme: &Theme) -> Div {
    div()
        .w_full()
        .max_w(CONTENT_WIDTH)
        .text_color(theme.text_2)
        .child(text.to_owned())
}

fn logo_orb(spinning: bool, theme: &Theme) -> Div {
    div()
        .relative()
        .size(ORB_SIZE)
        .flex()
        .items_center()
        .justify_center()
        .when(spinning, |this| {
            this.child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(widgets::icon(Icon::Arc, ARC_SIZE, theme.brand).with_animation(
                        "sign-in-spin",
                        Animation::new(SPIN_PERIOD).repeat(),
                        |arc, delta| arc.with_transformation(Transformation::rotate(percentage(delta))),
                    )),
            )
        })
        .child(widgets::logo_tile(LOGO_TILE))
}

fn steps(current: usize, theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_size(TEXT_TECHNICAL)
        .text_color(theme.text_2)
        .children((1..=STEPS).map(|step| {
            div()
                .w(STEP_BAR.0)
                .h(STEP_BAR.1)
                .rounded_full()
                .bg(if step <= current { theme.brand } else { theme.track })
        }))
        .child(s::step_of(current, STEPS))
}
