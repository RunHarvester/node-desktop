//! The wide window's sidebar, as in Finder: a glass column that runs the full height of the window, the account at
//! the top, grey section titles, an icon and a name per section with a light plate under the chosen one, and a short
//! live status with *Hide details* at the bottom. It is part of the window's glass: a faint dark tint separates it
//! from the content, and the system's blur shows through.

use gpui::{Context, Div, ElementId, FontWeight, Pixels, Window, div, prelude::*, px};

use super::{
    app::AppView,
    controls::{child_id, keyboard_focus, transparent},
    motion::{self, Hover},
    orb::dot_colour,
    titlebar, widgets,
};
use crate::{
    icons::Icon,
    prefs::Section,
    strings as s,
    theme::{RADIUS_CONTROL, TEXT_BODY, TEXT_LABEL, TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::{format::format_megabits, status::StatusView},
};

pub const SIDEBAR_WIDTH: Pixels = px(220.);
pub const SIDEBAR_PADDING: Pixels = px(12.);
const ITEM_HEIGHT: Pixels = px(36.);
const ITEM_ICON: Pixels = px(16.);
/// Room for the e-mail and the node name: the sidebar less its padding, the avatar, the menu button and their gaps.
const ACCOUNT_TEXT_WIDTH: Pixels = px(112.);
const LIVE_DOT: Pixels = px(8.);

const SECTIONS: [(Section, Icon, &str); 4] = [
    (Section::Home, Icon::Home, s::NAV_HOME),
    (Section::Activity, Icon::Activity, s::NAV_ACTIVITY),
    (Section::Access, Icon::Users, s::NAV_ACCESS),
    (Section::Limits, Icon::Sliders, s::NAV_LIMITS),
];

/// The name of a section, as the sidebar and the header over the content show it.
pub fn section_title(section: Section) -> &'static str {
    SECTIONS
        .iter()
        .find(|(known, ..)| *known == section)
        .map_or("", |(_, _, title)| title)
}

impl AppView {
    pub(super) fn render_sidebar(
        &self,
        status: &StatusView,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut items = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_0p5()
            .px(SIDEBAR_PADDING)
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1p5()
                    .text_size(TEXT_LABEL)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_3)
                    .child(s::NAV_TITLE),
            );

        for (section, glyph, label) in SECTIONS {
            items = items.child(self.render_nav_item(section, glyph, label, theme, window, cx));
        }

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(SIDEBAR_WIDTH)
            .h_full()
            .bg(theme.sunken)
            .border_r_1()
            .border_color(theme.divider)
            // The strip the window's bar (or, on macOS, the traffic lights) takes: the sidebar is the full height.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(titlebar::strip_height(window))
                    .pl_4()
                    .when(titlebar::shows_brand(window), |this| {
                        this.child(titlebar::brand(theme, window))
                    }),
            )
            .child(div().px(SIDEBAR_PADDING).pt_1p5().child(self.render_account(
                ACCOUNT_TEXT_WIDTH,
                theme.control,
                theme,
                window,
                cx,
            )))
            .child(items)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p(SIDEBAR_PADDING)
                    .border_t_1()
                    .border_color(theme.divider)
                    .child(self.render_live_status(status, theme))
                    .child(self.render_details_toggle(cx)),
            )
    }

    /// The state and the speed right now, so the sidebar says whether the node works whichever section is open.
    fn render_live_status(&self, status: &StatusView, theme: &Theme) -> Div {
        let (down, up) = if status.live {
            (self.stats.speed_down_bytes_per_sec, self.stats.speed_up_bytes_per_sec)
        } else {
            (0, 0)
        };

        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .px_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(TEXT_NOTE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .flex_none()
                            .size(LIVE_DOT)
                            .rounded_full()
                            .bg(dot_colour(status.tone, theme)),
                    )
                    .child(div().min_w_0().truncate().child(status.title.clone())),
            )
            .when(status.live, |this| {
                this.child(
                    div()
                        .pl(LIVE_DOT + px(8.))
                        .text_size(TEXT_TECHNICAL)
                        .text_color(theme.text_2)
                        .child(s::speed_pair(&format_megabits(down), &format_megabits(up))),
                )
            })
    }

    fn render_nav_item(
        &self,
        section: Section,
        glyph: Icon,
        label: &'static str,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = section == self.prefs.section;
        let id = ElementId::Name(label.into());
        let hover = Hover::new(id.clone(), motion::FAST, window, cx);
        // 0 → 1 as the plate settles under the item; frames are asked for only while it moves.
        let plate = motion::animated(
            child_id(&id, "plate"),
            if selected { 1.0 } else { 0.0 },
            motion::DEFAULT,
            window,
            cx,
        );
        let colour = if selected {
            theme.text
        } else {
            motion::mix(theme.text_2, theme.text, hover.t)
        };
        let fill = motion::mix(
            motion::mix(transparent(theme.hover), theme.hover, hover.t),
            theme.selected,
            plate,
        );
        let ring = theme.focus_ring();

        div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_2p5()
            .h(ITEM_HEIGHT)
            .px_3()
            .rounded(RADIUS_CONTROL)
            .border_1()
            .border_color(motion::mix(transparent(theme.border), theme.border, plate))
            .bg(fill)
            .text_size(TEXT_BODY)
            .font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(colour)
            .cursor_pointer()
            .tab_index(0)
            .when(keyboard_focus(cx), |this| this.focus(move |style| style.shadow(ring)))
            .on_hover(hover.listener())
            .on_click(cx.listener(move |this, _, _, cx| this.select_section(section, cx)))
            .child(widgets::icon(glyph, ITEM_ICON, colour))
            .child(label)
    }
}
