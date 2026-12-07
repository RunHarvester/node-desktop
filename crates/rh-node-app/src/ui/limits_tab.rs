//! Limits tab: speed, daily cap, upload and monthly volume sliders, the weekly schedule, pauses on battery and metered
//! connections, and the UDP and local network switches.

use gpui::{Context, Div, FontWeight, Pixels, Window, div, prelude::*, px};
use rh_node_core::{Limits, state::HOURS_PER_DAY};

use super::{
    app::AppView,
    controls::Toggle,
    slider::Slider,
    widgets::{self, Tone},
};
use crate::{
    fonts,
    icons::Icon,
    strings as s,
    theme::{RADIUS_BADGE, TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::{
        format::{format_bytes, format_speed_limit},
        limits::{
            cap_presets, format_gigabytes, format_upload, grid_from_schedule, limit_at, monthly_presets, narrow,
            schedule_from_grid, speed_presets, stop_count, stop_for, upload_presets,
        },
    },
};

const SLIDER_WIDTH: Pixels = px(200.);
const VALUE_WIDTH: Pixels = px(84.);
const CELL_HEIGHT: Pixels = px(16.);
const DAY_LABEL_WIDTH: Pixels = px(36.);

#[derive(Clone, Copy)]
enum Limit {
    Speed,
    Cap,
    Upload,
    Monthly,
}

impl AppView {
    pub(super) fn render_limits(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let limits = &self.settings.limits;
        let speed = limits
            .max_bytes_per_sec
            .map_or_else(|| s::LIMIT_NONE.to_owned(), format_speed_limit);
        let cap = limits
            .daily_cap_bytes
            .map_or_else(|| s::LIMIT_NONE.to_owned(), format_bytes);
        let upload = (limits.upload_limit_mbps > 0).then(|| u64::from(limits.upload_limit_mbps));
        let upload_value = upload.map_or_else(|| s::LIMIT_NONE.to_owned(), format_upload);
        let monthly = limits.monthly_limit_gb.map(u64::from);
        let monthly_value = monthly.map_or_else(|| s::LIMIT_NONE.to_owned(), format_gigabytes);

        let list = widgets::panel(s::LIMITS_TITLE, s::LIMITS_NOTE, theme)
            .child(
                widgets::row("limit-speed", theme, window, cx)
                    .child(widgets::tile(Icon::Gauge, theme))
                    .child(div().flex_1().child(s::LIMIT_SPEED))
                    .child(self.limit_slider(Limit::Speed, limits.max_bytes_per_sec, speed, theme, cx)),
            )
            .child(
                widgets::row("limit-cap", theme, window, cx)
                    .child(widgets::tile(Icon::Layers, theme))
                    .child(div().flex_1().child(s::LIMIT_DAILY_CAP))
                    .child(self.limit_slider(Limit::Cap, limits.daily_cap_bytes, cap, theme, cx)),
            )
            .child(
                widgets::row("limit-upload", theme, window, cx)
                    .child(widgets::tile(Icon::Up, theme))
                    .child(label_with_hint(s::LIMIT_UPLOAD, s::LIMIT_UPLOAD_HINT, theme))
                    .child(self.limit_slider(Limit::Upload, upload, upload_value, theme, cx)),
            )
            .child(
                widgets::row("limit-monthly", theme, window, cx)
                    .child(widgets::tile(Icon::Layers, theme))
                    .child(label_with_hint(s::LIMIT_MONTHLY, s::LIMIT_MONTHLY_HINT, theme))
                    .child(self.limit_slider(Limit::Monthly, monthly, monthly_value, theme, cx)),
            )
            .child(
                widgets::row("limit-schedule", theme, window, cx)
                    .items_start()
                    .py_3()
                    .child(widgets::tile(Icon::Clock, theme))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(s::LIMIT_SCHEDULE)
                            .child(
                                div()
                                    .text_size(TEXT_TECHNICAL)
                                    .text_color(theme.text_2)
                                    .child(s::LIMIT_SCHEDULE_HINT),
                            )
                            .child(self.render_week(limits, theme, cx)),
                    ),
            )
            .child(self.switch_row(
                "limit-battery",
                Icon::Battery,
                s::LIMIT_BATTERY,
                s::LIMIT_BATTERY_HINT,
                limits.pause_on_battery,
                theme,
                window,
                cx,
                |limits| {
                    limits.pause_on_battery = !limits.pause_on_battery;
                },
            ))
            .child(self.switch_row(
                "limit-metered",
                Icon::Wifi,
                s::LIMIT_METERED,
                s::LIMIT_METERED_HINT,
                limits.pause_on_metered,
                theme,
                window,
                cx,
                |limits| {
                    limits.pause_on_metered = !limits.pause_on_metered;
                },
            ))
            .child(self.switch_row(
                "limit-udp",
                Icon::Globe,
                s::LIMIT_UDP,
                s::LIMIT_UDP_HINT,
                limits.allow_udp,
                theme,
                window,
                cx,
                |limits| {
                    limits.allow_udp = !limits.allow_udp;
                },
            ))
            .child(self.toggle_row(
                "limit-lan",
                Icon::Home,
                s::LIMIT_LAN,
                s::LIMIT_LAN_HINT,
                limits.allow_local_network,
                theme,
                window,
                cx,
                // Switching it on asks first; switching it off needs no warning.
                |this, cx| {
                    if this.settings.limits.allow_local_network {
                        this.update_limits(|limits| limits.allow_local_network = false, cx);
                    } else {
                        this.lan_warning_open = true;
                        cx.notify();
                    }
                },
            ));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(list)
            .when_some(self.limits_error.clone(), |this, error| {
                this.child(widgets::note(None, error, Tone::Warn, theme))
            })
    }

    fn limit_slider(
        &self,
        which: Limit,
        current: Option<u64>,
        value: String,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let (id, presets) = match which {
            Limit::Speed => ("speed-slider", speed_presets()),
            Limit::Cap => ("cap-slider", cap_presets()),
            Limit::Upload => ("upload-slider", upload_presets()),
            Limit::Monthly => ("monthly-slider", monthly_presets()),
        };
        let stop = stop_for(current, &presets);
        let stops = stop_count(&presets);
        let view = cx.entity().downgrade();

        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(SLIDER_WIDTH)
                    .child(Slider::new(id, stops, stop, move |stop, _, cx| {
                        let limit = limit_at(stop, &presets);

                        view.update(cx, |this, cx| {
                            this.update_limits(
                                |limits| match which {
                                    Limit::Speed => limits.max_bytes_per_sec = limit,
                                    Limit::Cap => limits.daily_cap_bytes = limit,
                                    Limit::Upload => limits.upload_limit_mbps = narrow(limit).unwrap_or(0),
                                    Limit::Monthly => limits.monthly_limit_gb = narrow(limit),
                                },
                                cx,
                            );
                        })
                        .ok();
                    })),
            )
            .child(
                div()
                    .w(VALUE_WIDTH)
                    .text_right()
                    .font_family(fonts::MONO)
                    .text_size(TEXT_TECHNICAL)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_2)
                    .child(value),
            )
    }

    fn render_week(&self, limits: &Limits, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let grid = grid_from_schedule(&limits.schedule);
        let mut week = div().flex().flex_col().gap_0p5().mt_2();

        for (day, hours) in grid.iter().enumerate() {
            let mut line = div().flex().items_center().gap_0p5().child(
                div()
                    .w(DAY_LABEL_WIDTH)
                    .flex_none()
                    .font_family(fonts::MONO)
                    .text_size(TEXT_TECHNICAL)
                    .text_color(theme.text_2)
                    .child(s::WEEKDAYS[day]),
            );

            for (hour, on) in hours.iter().enumerate() {
                let (rest, hover) = if *on {
                    (theme.brand, theme.brand_active)
                } else {
                    (theme.track, theme.track_hover)
                };

                line = line.child(
                    div()
                        .id(("cell", day * HOURS_PER_DAY + hour))
                        .flex_1()
                        .h(CELL_HEIGHT)
                        .rounded(RADIUS_BADGE)
                        .bg(rest)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_hour(day, hour, cx))),
                );
            }

            week = week.child(line);
        }

        week.child(
            div()
                .flex()
                .justify_between()
                .pl(DAY_LABEL_WIDTH)
                .pt_1()
                .font_family(fonts::MONO)
                .text_size(TEXT_TECHNICAL)
                .text_color(theme.text_3)
                .children(s::HOUR_TICKS),
        )
    }

    fn toggle_hour(&mut self, day: usize, hour: usize, cx: &mut Context<Self>) {
        let mut grid = grid_from_schedule(&self.settings.limits.schedule);

        grid[day][hour] = !grid[day][hour];

        // The core has no "never" schedule; turning off the last hour is ignored.
        if let Some(schedule) = schedule_from_grid(&grid) {
            self.update_limits(|limits| limits.schedule = schedule, cx);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn switch_row(
        &self,
        id: &'static str,
        glyph: Icon,
        text: &'static str,
        hint: &'static str,
        on: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: fn(&mut Limits),
    ) -> impl IntoElement {
        self.toggle_row(id, glyph, text, hint, on, theme, window, cx, move |this, cx| {
            this.update_limits(change, cx);
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn toggle_row(
        &self,
        id: &'static str,
        glyph: Icon,
        text: &'static str,
        hint: &'static str,
        on: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
        toggle: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        widgets::row(id, theme, window, cx)
            .child(widgets::tile(glyph, theme))
            .child(label_with_hint(text, hint, theme))
            .child(Toggle::new(text, on).on_click(cx.listener(move |this, _, _, cx| toggle(this, cx))))
    }
}

fn label_with_hint(text: &'static str, hint: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(text)
        .child(div().text_size(TEXT_NOTE).text_color(theme.text_2).child(hint))
}
