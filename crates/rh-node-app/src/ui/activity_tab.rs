//! Activity tab: both speeds with the live chart, today's figures and hourly volume. Volumes only, never sites.

use chrono::{Local, Timelike as _};
use gpui::{App, Context, Div, FontWeight, Pixels, Rgba, Window, div, prelude::*, px, relative};

use super::{
    app::AppView,
    chart::{Series, live_chart},
    controls::Button,
    motion, widgets,
};
use crate::{
    icons::Icon,
    strings as s,
    theme::{TEXT_LABEL, TEXT_NOTE, TEXT_TECHNICAL, Theme},
    view_model::{
        activity::{ActivityView, activity_view},
        format::{format_bytes, format_megabits},
        status::StatusView,
    },
};

const PLOT_HEIGHT: Pixels = px(112.);
const HOURS_HEIGHT: Pixels = px(96.);
const MIN_BAR: Pixels = px(2.);
const BAR_RADIUS: Pixels = px(2.);
const BAR_GAP: Pixels = px(3.);
const SPEED_VALUE: Pixels = px(26.);
const KPI_VALUE: Pixels = px(20.);
const LEGEND_DOT: Pixels = px(8.);
const FUTURE_HOUR_OPACITY: f32 = 0.35;

impl AppView {
    pub(super) fn render_activity(
        &self,
        status: &StatusView,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut stats = self.stats.clone();
        let (down, up): (Vec<u64>, Vec<u64>) = if status.live {
            (
                self.live_samples.iter().copied().collect(),
                self.live_up_samples.iter().copied().collect(),
            )
        } else {
            stats.speed_down_bytes_per_sec = 0;
            stats.speed_up_bytes_per_sec = 0;
            (vec![0; self.live_samples.len()], vec![0; self.live_up_samples.len()])
        };
        let view = activity_view(&stats, self.settings.limits.daily_cap_bytes, &down, &up);
        let down = motion::animated(
            "speed-down",
            stats.speed_down_bytes_per_sec as f32,
            motion::DATA,
            window,
            cx,
        );
        let up = motion::animated(
            "speed-up",
            stats.speed_up_bytes_per_sec as f32,
            motion::DATA,
            window,
            cx,
        );
        let speeds = (format_megabits(down as u64), format_megabits(up as u64));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.render_live(&view, speeds, status.live, theme, window, cx))
            .child(render_kpis(&view, theme, window, cx))
            .child(self.render_hours(&view, theme, window, cx))
    }

    fn render_live(
        &self,
        view: &ActivityView,
        (down, up): (String, String),
        live: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let speed = |colour: Rgba, caption: &str, value: String| {
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_size(TEXT_TECHNICAL)
                        .text_color(theme.text_2)
                        .child(div().size(LEGEND_DOT).rounded_full().bg(colour))
                        .child(caption.to_owned()),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_1()
                        .child(
                            div()
                                .text_size(SPEED_VALUE)
                                .line_height(px(32.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(value),
                        )
                        .child(div().text_size(TEXT_NOTE).text_color(theme.text_3).child(s::RATE_UNIT)),
                )
        };
        let has_traffic = live && view.live_down.iter().chain(&view.live_up).any(|bar| *bar > 0.0);
        let series = vec![
            Series {
                samples: view.live_down.clone(),
                colour: theme.chart_down,
            },
            Series {
                samples: view.live_up.clone(),
                colour: theme.chart_up,
            },
        ];
        let axis = |text: String| div().text_size(TEXT_LABEL).text_color(theme.text_3).child(text);

        widgets::card(theme)
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_8()
                    .child(speed(theme.chart_down, s::DOWNLOAD, down))
                    .child(speed(theme.chart_up, s::UPLOAD, up)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .relative()
                            .h(PLOT_HEIGHT)
                            .child(live_chart(series, self.sample_seq, live, theme, window, cx))
                            // The speed scale belongs to the top grid line, not to the time axis below.
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .pr_1p5()
                                    .child(axis(s::chart_scale(&view.live_top))),
                            )
                            .when(!has_traffic, |this| {
                                this.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            div()
                                                .px_2()
                                                .text_color(theme.text_3)
                                                .text_size(TEXT_NOTE)
                                                .child(s::NO_TRAFFIC),
                                        ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(axis(s::CHART_START.to_owned()))
                            .child(axis(s::CHART_END.to_owned())),
                    ),
            )
    }

    fn render_hours(&self, view: &ActivityView, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let busiest = self.stats.hourly_bytes.iter().copied().max().unwrap_or(0);
        let note = if view.has_hourly {
            s::hourly_max(&format_bytes(busiest))
        } else {
            String::new()
        };
        let panel = widgets::panel(s::HOURLY_TITLE, &note, theme);
        let now_hour = Local::now().hour() as usize;

        if !view.has_hourly {
            return panel.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .px_6()
                    .py_6()
                    .text_center()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(s::HOURLY_EMPTY))
                    .child(
                        div()
                            .w_full()
                            .text_size(TEXT_NOTE)
                            .text_color(theme.text_2)
                            .child(s::HOURLY_EMPTY_HINT),
                    )
                    .child(
                        div().mt_1().child(
                            Button::new("open-proxy-profiles", s::OPEN_PROXY_PROFILES)
                                .small()
                                .icon(Icon::External)
                                .on_click(cx.listener(|this, _, _, cx| this.open_proxy_profiles(cx))),
                        ),
                    ),
            );
        }

        let mut bars = div().h(HOURS_HEIGHT).flex().items_end().gap(BAR_GAP).px_4().pt_4();

        for (hour, bar) in view.hours.iter().enumerate() {
            let height = motion::animated(("hour-bar", hour), bar.fraction, motion::DATA, window, cx);
            // Bars are both directions together, so they take a neutral colour, not the download series' blue.
            let (rest, hover) = if bar.fraction > 0.0 {
                (theme.text_3, theme.text_2)
            } else {
                (theme.track, theme.track_hover)
            };
            // Hours still to come are not "no traffic"; they stay faint.
            let future = hour > now_hour;

            bars = bars.child(
                div()
                    .id(("hour", hour))
                    .flex_1()
                    .h(relative(height))
                    .min_h(MIN_BAR)
                    .rounded_t(BAR_RADIUS)
                    .bg(rest)
                    .when(future, |this| this.opacity(FUTURE_HOUR_OPACITY))
                    .hover(move |style| style.bg(hover))
                    .tooltip(super::tooltip::text(bar.tooltip.clone())),
            );
        }

        panel.child(bars).child(
            div()
                .flex()
                .justify_between()
                .px_4()
                .pt_1p5()
                .pb_3()
                .text_size(TEXT_LABEL)
                .text_color(theme.text_3)
                .children(s::HOUR_TICKS),
        )
    }
}

/// Three plain figures in one card: the number carries the meaning, so no decorative icons.
fn render_kpis(view: &ActivityView, theme: &Theme, window: &mut Window, cx: &mut App) -> Div {
    let kpi = |value: &str, caption: &str| {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .px_4()
            .py_3()
            .child(
                div()
                    .text_size(KPI_VALUE)
                    .line_height(px(26.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(value.to_owned()),
            )
            .child(
                div()
                    .text_size(TEXT_TECHNICAL)
                    .text_color(theme.text_2)
                    .child(caption.to_owned()),
            )
    };
    let divider = || div().w(px(1.)).my_3().bg(theme.divider);
    let today = kpi(&view.today, &view.today_caption);
    let today = match view.cap_fraction {
        Some(used) => {
            today.child(
                div()
                    .mt_2()
                    .child(widgets::meter("cap-used", used, theme.chart_down, theme, window, cx)),
            )
        }
        None => today,
    };

    widgets::glass(theme)
        .flex()
        .child(today)
        .child(divider())
        .child(kpi(&view.open_sessions, s::OPEN_SESSIONS))
        .child(divider())
        .child(kpi(&view.sessions_today, s::SESSIONS_TODAY))
}
