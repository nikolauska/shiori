//! Statistics: what the list adds up to, and how much was watched each
//! month. The numbers come from `shiori_app::stats`.

use gpui::{
    App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement as _, Styled, Subscription, Window, div, px,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use shiori_app::t;

use shiori_app::stats::{Stats, compute};

use crate::ui::model::Model;
use crate::ui::{format, icons, style};

/// Months shown in the chart; older ones still count in the totals.
const MONTHS_SHOWN: usize = 12;
const CHART_HEIGHT: f32 = 120.;

pub struct StatsPage {
    model: Entity<Model>,
    _subscriptions: Vec<Subscription>,
}

impl StatsPage {
    pub fn new(model: Entity<Model>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![cx.observe(&model, |_, _, cx| cx.notify())];
        Self {
            model,
            _subscriptions: subscriptions,
        }
    }
}

fn section(title: impl Into<SharedString>, cx: &App) -> gpui::Div {
    div()
        .font_semibold()
        .pt_2()
        .child(title.into())
        .text_color(cx.theme().foreground)
}

fn tile(label: String, value: String, cx: &App) -> impl IntoElement {
    v_flex()
        .flex_1()
        .min_w_0()
        .p_3()
        .gap_0p5()
        .rounded_md()
        .border_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(div().text_2xl().font_semibold().child(value))
}

/// 12345 as "12 345": long totals are read faster in groups.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

impl StatsPage {
    fn render_months(&self, stats: &Stats, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let Some(&((first_year, first_month), _)) = stats.months.first() else {
            return v_flex().child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(t!("stats-no-activity")),
            );
        };
        let shown = &stats.months[stats.months.len().saturating_sub(MONTHS_SHOWN)..];
        let max = shown.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
        let accent = style::accent(cx);
        let bars = shown.iter().enumerate().map(|(ix, &((year, month), n))| {
            let name = format::month_short(month);
            let height = CHART_HEIGHT * n as f32 / max as f32;
            let tip = t!(
                "stats-month-tip",
                month = &name,
                number = month,
                year = year.to_string(),
                count = n
            );
            v_flex()
                .id(("month", ix))
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_1()
                // The whole column answers the hover, not just a thin bar.
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .child(
                    div()
                        .h(px(CHART_HEIGHT))
                        .w_full()
                        .flex()
                        .items_end()
                        .justify_center()
                        .child(
                            div()
                                .w(px(18.))
                                // A month with episodes always shows a sliver.
                                .h(px(if n > 0 { height.max(3.) } else { 0. }))
                                .rounded_t(px(4.))
                                .bg(accent),
                        ),
                )
                .child(div().text_xs().text_color(muted).child(name))
        });
        let since = t!(
            "stats-per-month",
            month = format::month_short(first_month),
            number = first_month,
            year = first_year.to_string()
        );
        v_flex()
            .gap_2()
            .child(div().text_xs().text_color(muted).child(since))
            .child(h_flex().gap_1().children(bars))
    }

    fn render_scores(&self, stats: &Stats, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let max = stats.scores.iter().copied().max().unwrap_or(0).max(1);
        let accent = style::accent(cx);
        let track = cx.theme().secondary;
        v_flex().gap_1().children((1..=10).rev().map(|score| {
            let n = stats.scores[score - 1];
            h_flex()
                .gap_2()
                .text_xs()
                .child(
                    div()
                        .w(px(18.))
                        .text_right()
                        .text_color(muted)
                        .child(score.to_string()),
                )
                .child(
                    div().flex_1().h(px(8.)).rounded_sm().bg(track).child(
                        div()
                            .h_full()
                            .w(gpui::relative(n as f32 / max as f32))
                            .rounded_r(px(4.))
                            .bg(accent),
                    ),
                )
                .child(div().w(px(28.)).text_color(muted).child(n.to_string()))
        }))
    }

    fn chips(items: &[(String, usize)], cx: &App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        h_flex()
            .flex_wrap()
            .gap_1p5()
            .children(items.iter().map(|(name, n)| {
                h_flex()
                    .gap_1p5()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .text_sm()
                    .child(name.clone())
                    .child(div().text_color(muted).child(n.to_string()))
            }))
    }
}

impl Render for StatsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stats = compute(
            self.model.read(cx).state(),
            Timestamp::now(),
            &TimeZone::system(),
        );
        let muted = cx.theme().muted_foreground;
        let completed = stats
            .by_status
            .iter()
            .find(|(s, _)| *s == shiori_core::ListStatus::Completed)
            .map_or(0, |(_, n)| *n);
        let hours = stats.minutes / 60;
        let mean = stats.mean_score.map_or("–".to_owned(), |m| {
            shiori_app::i18n::decimal(f64::from(m), 1)
        });
        let statuses = h_flex()
            .flex_wrap()
            .gap_4()
            .children(stats.by_status.iter().map(|&(status, n)| {
                h_flex()
                    .gap_1p5()
                    .text_sm()
                    .child(Icon::new(icons::status_icon(status)).text_color(muted))
                    .child(format::status_label(status))
                    .child(div().text_color(muted).child(n.to_string()))
            }));
        v_flex()
            .id("stats")
            .size_full()
            .overflow_y_scroll()
            .px_4()
            .pt_3()
            .pb_6()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .items_baseline()
                    .child(div().text_lg().font_semibold().child(t!("stats-title")))
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(t!("stats-all-time")),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .child(tile(t!("stats-hours"), grouped(hours), cx))
                    .child(tile(t!("stats-episodes"), grouped(stats.episodes), cx))
                    .child(tile(t!("stats-completed"), grouped(completed as u64), cx))
                    .child(tile(t!("stats-mean-score"), mean, cx)),
            )
            .child(statuses)
            .child(section(t!("stats-activity"), cx))
            .child(self.render_months(&stats, cx))
            .child(
                h_flex()
                    .gap_6()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(section(t!("stats-your-scores"), cx))
                            .child(self.render_scores(&stats, cx)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(section(t!("stats-top-genres"), cx))
                            .child(Self::chips(&stats.genres, cx))
                            .child(section(t!("stats-top-studios"), cx))
                            .child(Self::chips(&stats.studios, cx)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(t!("stats-footnote")),
            )
    }
}
