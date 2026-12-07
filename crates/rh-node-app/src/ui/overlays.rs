//! The "⋯" app menu, the one-time "still running in the tray" dialog and the local network warning. All enter with the Control Center's
//! overlay motion: fade plus a 4px rise.

use gpui::{
    Animation, AnimationExt as _, App, ClickEvent, Context, Div, ElementId, FontWeight, Pixels, Rgba, Window, div,
    prelude::*, px,
};
use rh_node_core::APP_VERSION;

use super::{
    app::AppView,
    controls::{Button, Toggle, keyboard_focus},
    motion::{self, Hover},
    sidebar::SIDEBAR_PADDING,
    titlebar,
    widgets::{self, ICON_SIZE},
};
use crate::{
    fonts,
    icons::Icon,
    strings as s,
    theme::{RADIUS_CARD, RADIUS_CONTROL, RADIUS_OVERLAY, TEXT_LABEL, TEXT_NOTE, TEXT_SECTION, TEXT_TECHNICAL, Theme},
    update_status::{STORE_BUILD, UpdateCommand},
};

const MENU_WIDTH: Pixels = px(288.);
const MENU_TOP: f32 = 56.;
/// In the wide window the menu opens under the account at the top of the sidebar: the window's bar, the sidebar's
/// padding and the account row come first.
const MENU_BELOW_ACCOUNT: f32 = 60.;
/// Anchored under the "⋯" button on the right of the main column, so it fits the narrow window.
const MENU_RIGHT_INSET: Pixels = px(12.);
const ITEM_HEIGHT: Pixels = px(36.);
const DIALOG_WIDTH: Pixels = px(380.);
/// Space kept free around a dialog, and its own padding (`p_5`) and border; the text inside gets what is left.
const DIALOG_MARGIN: f32 = 16.;
const DIALOG_PADDING: f32 = 20.;
const DIALOG_BORDER: f32 = 1.;
/// The label column of the About rows; the value gets the rest.
const ABOUT_LABEL_WIDTH: f32 = 92.;
const ABOUT_ROW_GAP: f32 = 12.;
const ENTRY_SHIFT: f32 = 4.;
const ABOUT_ROW_HEIGHT: Pixels = px(26.);
const ABOUT_LOGO: Pixels = px(40.);

#[allow(clippy::too_many_arguments)]
fn menu_item(
    id: &'static str,
    glyph: Icon,
    text: &str,
    end: Option<&str>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover = Hover::new(id, motion::FAST, window, cx);
    let ring = theme.focus_ring();

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2p5()
        .h(ITEM_HEIGHT)
        .px_2p5()
        .rounded(RADIUS_CONTROL)
        .bg(motion::mix(Rgba { a: 0.0, ..theme.hover }, theme.hover, hover.t))
        .cursor_pointer()
        .tab_index(0)
        .when(keyboard_focus(cx), |this| this.focus(move |style| style.shadow(ring)))
        .on_hover(hover.listener())
        .on_click(on_click)
        .child(widgets::icon(
            glyph,
            ICON_SIZE,
            motion::mix(theme.text_3, theme.text, hover.t),
        ))
        .child(div().flex_1().child(text.to_owned()))
        .when_some(end, |this, end| {
            this.child(
                div()
                    .font_family(fonts::MONO)
                    .text_size(TEXT_TECHNICAL)
                    .text_color(theme.text_2)
                    .child(end.to_owned()),
            )
        })
}

/// A menu row that only informs: no hover, no click.
fn menu_note(glyph: Icon, text: &str, theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2p5()
        .py_2()
        .px_2p5()
        .text_color(theme.text_2)
        .child(widgets::icon(glyph, ICON_SIZE, theme.text_3))
        .child(div().flex_1().child(text.to_owned()))
}

/// A menu row with an on/off setting: the whole row toggles it, the switch shows the state.
#[allow(clippy::too_many_arguments)]
fn menu_switch(
    id: &'static str,
    glyph: Icon,
    text: &str,
    hint: &str,
    on: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover = Hover::new(id, motion::FAST, window, cx);
    let ring = theme.focus_ring();

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2p5()
        .py_2()
        .px_2p5()
        .rounded(RADIUS_CONTROL)
        .bg(motion::mix(Rgba { a: 0.0, ..theme.hover }, theme.hover, hover.t))
        .cursor_pointer()
        .tab_index(0)
        .when(keyboard_focus(cx), |this| this.focus(move |style| style.shadow(ring)))
        .on_hover(hover.listener())
        .on_click(on_click)
        .child(widgets::icon(
            glyph,
            ICON_SIZE,
            motion::mix(theme.text_3, theme.text, hover.t),
        ))
        .child(
            div().flex().flex_col().flex_1().min_w_0().child(text.to_owned()).child(
                div()
                    .text_size(TEXT_NOTE)
                    .text_color(theme.text_2)
                    .child(hint.to_owned()),
            ),
        )
        .child(Toggle::new(ElementId::NamedChild(Box::new(id.into()), "switch".into()), on).passive())
}

/// The dialog's width and the width of the text inside it. GPUI lays out text against a percentage width as one line
/// and lets it run out of its box, so a dialog gets a definite width and so does everything wrapped inside.
fn dialog_size(window: &Window) -> (Pixels, Pixels) {
    let width = (window.viewport_size().width - px(DIALOG_MARGIN * 2.)).min(DIALOG_WIDTH);

    (width, width - px((DIALOG_PADDING + DIALOG_BORDER) * 2.))
}

fn enter(id: impl Into<ElementId>, element: Div) -> impl IntoElement {
    element.with_animation(
        id,
        Animation::new(motion::DEFAULT).with_easing(motion::ease_out),
        |this, t| this.opacity(t),
    )
}

impl AppView {
    pub(super) fn render_menu(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let autostart = self.settings.autostart;
        let auto_update = self.settings.install_updates_automatically;

        let toggle_autostart = cx.listener(move |this, _, _, cx| {
            this.set_autostart(!autostart);
            cx.notify();
        });
        let toggle_update = cx.listener(move |this, _, _, cx| {
            this.set_auto_update(!auto_update);
            cx.notify();
        });
        let check = cx.listener(|this, _, _, cx| {
            this.send_update_command(UpdateCommand::CheckNow);
            this.menu_open = false;
            cx.notify();
        });
        let site = cx.listener(|this, _, _, cx| {
            this.open_site(cx);
            this.menu_open = false;
            cx.notify();
        });
        let about = cx.listener(|this, _, _, cx| {
            this.menu_open = false;
            this.about_open = true;
            cx.notify();
        });
        let sign_out = cx.listener(|this, _, _, cx| this.sign_out(cx));
        let quit = cx.listener(|this, _, window, cx| this.quit(window, cx));

        let wide = self.wide();
        let wide_top = f32::from(titlebar::strip_height(window)) + MENU_BELOW_ACCOUNT;
        let mut menu = div()
            .id("menu")
            .absolute()
            .left(if wide {
                SIDEBAR_PADDING
            } else {
                super::left_pane::PANE_WIDTH - MENU_RIGHT_INSET - MENU_WIDTH
            })
            .w(MENU_WIDTH)
            .flex()
            .flex_col()
            .p_2()
            .rounded(RADIUS_CARD)
            .border_1()
            .border_color(theme.border)
            .bg(theme.raised)
            .shadow(theme.overlay_shadow())
            .occlude()
            .child(menu_switch(
                "menu-autostart",
                Icon::Power,
                s::MENU_AUTOSTART,
                s::MENU_AUTOSTART_HINT,
                autostart,
                theme,
                window,
                cx,
                toggle_autostart,
            ))
            .when(STORE_BUILD, |this| {
                this.child(menu_note(Icon::Update, s::MENU_STORE_UPDATES, theme))
            })
            .when(!STORE_BUILD, |this| {
                this.child(menu_switch(
                    "menu-update",
                    Icon::Update,
                    s::MENU_AUTO_UPDATE,
                    s::MENU_AUTO_UPDATE_HINT,
                    auto_update,
                    theme,
                    window,
                    cx,
                    toggle_update,
                ))
                .child(menu_item(
                    "menu-check",
                    Icon::Refresh,
                    s::MENU_CHECK_UPDATES,
                    None,
                    theme,
                    window,
                    cx,
                    check,
                ))
            })
            .child(menu_item(
                "menu-site",
                Icon::External,
                s::MENU_OPEN_SITE,
                None,
                theme,
                window,
                cx,
                site,
            ))
            .child(menu_item(
                "menu-version",
                Icon::Info,
                s::MENU_VERSION,
                Some(APP_VERSION),
                theme,
                window,
                cx,
                about,
            ))
            .child(div().my_1().mx_1().h(px(1.)).bg(theme.divider));

        if !self.is_signed_out() {
            menu = menu.child(menu_item(
                "menu-sign-out",
                Icon::Logout,
                s::MENU_SIGN_OUT,
                None,
                theme,
                window,
                cx,
                sign_out,
            ));
        }

        let menu = menu.child(menu_item(
            "menu-quit",
            Icon::Close,
            s::MENU_QUIT,
            None,
            theme,
            window,
            cx,
            quit,
        ));

        div()
            .id("menu-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            // Occluding: a click outside the menu, on the "⋯" button too, only closes it. Without this the button
            // underneath got the same click and toggled the menu straight back open.
            .occlude()
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu_open = false;
                cx.notify();
            }))
            .child(menu.with_animation(
                "menu-enter",
                Animation::new(motion::DEFAULT).with_easing(motion::ease_out),
                move |this, t| {
                    let shift = ENTRY_SHIFT * (1.0 - t);

                    this.opacity(t).top(px(if wide { wide_top } else { MENU_TOP } - shift))
                },
            ))
    }

    /// Version, platform, who makes it and where to get help; opened from "Version" in the menu.
    pub(super) fn render_about(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (width, inner) = dialog_size(window);
        let value_width = inner - px(ABOUT_LABEL_WIDTH + ABOUT_ROW_GAP);
        let row = |label: &'static str, value: Div| {
            div()
                .flex()
                .items_center()
                .gap(px(ABOUT_ROW_GAP))
                .h(ABOUT_ROW_HEIGHT)
                .text_size(TEXT_NOTE)
                .child(
                    div()
                        .flex_none()
                        .w(px(ABOUT_LABEL_WIDTH))
                        .text_color(theme.text_2)
                        .child(label),
                )
                .child(div().flex().flex_none().justify_end().w(value_width).child(value))
        };
        let text = |value: &str| {
            div().child(widgets::ellipsize(
                value,
                FontWeight::NORMAL,
                TEXT_NOTE,
                value_width,
                window,
            ))
        };
        let link = |id: &'static str, label: &'static str, url: &'static str| {
            div()
                .id(id)
                .text_color(theme.info)
                .cursor_pointer()
                .hover(|style| style.underline())
                .on_click(cx.listener(move |_, _, _, cx| cx.open_url(url)))
                .child(label)
        };
        let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
        let close = cx.listener(|this, _, _, cx| {
            this.about_open = false;
            cx.notify();
        });

        let dialog = div()
            .id("about")
            .w(width)
            .flex()
            .flex_col()
            .gap_3()
            .p(px(DIALOG_PADDING))
            .rounded(RADIUS_OVERLAY)
            .border_1()
            .border_color(theme.border)
            .bg(theme.raised)
            .shadow(theme.overlay_shadow())
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(widgets::logo_tile(ABOUT_LOGO))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(s::APP_NAME))
                            .child(
                                div()
                                    .font_family(fonts::MONO)
                                    .text_size(TEXT_TECHNICAL)
                                    .text_color(theme.text_2)
                                    .child(APP_VERSION),
                            ),
                    ),
            )
            .child(
                div()
                    .w(inner)
                    .text_size(TEXT_NOTE)
                    .text_color(theme.text_2)
                    .child(s::ABOUT_TEXT),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(row(s::ABOUT_VERSION, text(APP_VERSION)))
                    .child(row(s::ABOUT_PLATFORM, text(&platform)))
                    .child(row(s::ABOUT_DEVELOPER, text(s::ABOUT_DEVELOPER_NAME)))
                    .child(row(
                        s::ABOUT_WEBSITE,
                        div().child(link("about-site", s::ABOUT_WEBSITE_LABEL, s::ABOUT_WEBSITE_URL)),
                    ))
                    .child(row(
                        s::ABOUT_SUPPORT,
                        div().child(link("about-support", s::ABOUT_SUPPORT_LABEL, s::ABOUT_SUPPORT_URL)),
                    ))
                    .child(row(s::ABOUT_LICENSE, text(s::ABOUT_LICENSE_NAME)))
                    .child(row(s::ABOUT_DATA, text(&self.data_dir.display().to_string()))),
            )
            // The footer is its own block: the copyright line wraps in the dialog's width and the button sits under it.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .mt_1()
                    .child(
                        div()
                            .w(inner)
                            .text_size(TEXT_LABEL)
                            .text_color(theme.text_3)
                            .child(s::ABOUT_COPYRIGHT),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .child(Button::new("about-close", s::ABOUT_CLOSE).small().on_click(close)),
                    ),
            );

        let backdrop = div()
            .id("about-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.overlay)
            .occlude()
            .on_click(cx.listener(|this, _, _, cx| {
                this.about_open = false;
                cx.notify();
            }))
            .child(dialog);

        enter(
            "about-dialog",
            div().absolute().top_0().left_0().size_full().child(backdrop),
        )
    }

    pub(super) fn render_close_hint(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (width, inner) = dialog_size(window);
        let dialog = div()
            .w(width)
            .flex()
            .flex_col()
            .gap_2()
            .p(px(DIALOG_PADDING))
            .rounded(RADIUS_OVERLAY)
            .border_1()
            .border_color(theme.border)
            .bg(theme.raised)
            .shadow(theme.overlay_shadow())
            .child(
                div()
                    .w(inner)
                    .text_size(TEXT_SECTION)
                    .line_height(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(s::CLOSE_HINT_TITLE),
            )
            .child(
                div()
                    .w(inner)
                    .text_size(TEXT_NOTE)
                    .text_color(theme.text_2)
                    .child(s::CLOSE_HINT_TEXT),
            )
            .child(
                div().flex().justify_end().mt_3().child(
                    Button::new("close-hint-ok", s::CLOSE_HINT_OK)
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| this.dismiss_close_hint(window, cx))),
                ),
            );

        enter(
            "close-hint",
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(theme.overlay)
                .occlude()
                .child(dialog),
        )
    }

    /// Asked before the local network switch turns on: what opens, what stays closed and what the node stops doing.
    pub(super) fn render_lan_warning(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (width, inner) = dialog_size(window);
        let paragraph = |text: &'static str| div().w(inner).text_size(TEXT_NOTE).text_color(theme.text_2).child(text);
        let cancel = cx.listener(|this, _, _, cx| {
            this.lan_warning_open = false;
            cx.notify();
        });
        let cancel_outside = cx.listener(|this, _, _, cx| {
            this.lan_warning_open = false;
            cx.notify();
        });
        let confirm = cx.listener(|this, _, _, cx| {
            this.lan_warning_open = false;
            this.update_limits(|limits| limits.allow_local_network = true, cx);
        });

        let dialog = div()
            .id("lan-warning")
            .w(width)
            .flex()
            .flex_col()
            .gap_2()
            .p(px(DIALOG_PADDING))
            .rounded(RADIUS_OVERLAY)
            .border_1()
            .border_color(theme.border)
            .bg(theme.raised)
            .shadow(theme.overlay_shadow())
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(inner)
                    .text_size(TEXT_SECTION)
                    .line_height(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(s::LAN_WARNING_TITLE),
            )
            .child(paragraph(s::LAN_WARNING_OPENS))
            .child(paragraph(s::LAN_WARNING_CLOSED))
            .child(paragraph(s::LAN_WARNING_POOL))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .mt_3()
                    .child(Button::new("lan-warning-cancel", s::LAN_WARNING_CANCEL).on_click(cancel))
                    .child(
                        Button::new("lan-warning-confirm", s::LAN_WARNING_CONFIRM)
                            .primary()
                            .on_click(confirm),
                    ),
            );

        enter(
            "lan-warning-dialog",
            div().absolute().top_0().left_0().size_full().child(
                div()
                    .id("lan-warning-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme.overlay)
                    .occlude()
                    .on_click(cancel_outside)
                    .child(dialog),
            ),
        )
    }
}
