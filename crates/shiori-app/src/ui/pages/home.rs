//! Home: anime with new episodes to watch, and what airs this week.

use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, ScrollHandle, SharedString, Styled,
    Subscription, Window, div, linear_color_stop, linear_gradient, point, prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use shiori_app::t;
use shiori_core::AnimeId;

use shiori_app::home::{airing_schedule, continue_watching, upcoming};

use crate::ui::model::Model;
use crate::ui::{format, poster, style};

pub struct HomePage {
    model: Entity<Model>,
    /// The Continue watching row, whose position decides which edges fade
    /// and which arrow buttons work.
    strip: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl HomePage {
    pub fn new(model: Entity<Model>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![cx.observe(&model, |_, _, cx| cx.notify())];
        Self {
            model,
            strip: ScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    /// Scrolls the Continue watching row by one row width, so the cards
    /// that were cut off at the edge come fully into view.
    fn scroll_strip(&mut self, forward: bool, cx: &mut Context<Self>) {
        let width = self.strip.bounds().size.width;
        let max = self.strip.max_offset().x;
        let offset = self.strip.offset();
        // gpui counts the offset down from 0 as the content moves left.
        let x = if forward {
            (offset.x - width).max(-max)
        } else {
            (offset.x + width).min(px(0.))
        };
        self.strip.set_offset(point(x, offset.y));
        cx.notify();
    }

    /// Clicking an anime shows it in the Watching list with the inspector.
    fn open(&self, id: AnimeId, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::inspector::open(&self.model, id, window, cx);
    }

    fn render_continue(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let mut items = continue_watching(model.state());
        let folders = !model.state().settings.library_folders.is_empty();
        let scanning = model.library.scanning;
        items.sort_by_key(|&(id, _)| model.next_available(id) != Some(true));
        let muted = cx.theme().muted_foreground;
        let cards = items.into_iter().map(|(id, new)| {
            let state = self.model.read(cx).state();
            let title: SharedString = state.title(id).into();
            let next = state.entries.get(&id).map_or(1, |e| e.watched_episodes + 1);
            let available = self.model.read(cx).next_available(id);
            let configured = folders
                || state
                    .anime_settings
                    .get(&id)
                    .is_some_and(|s| !s.folder.trim().is_empty());
            let poster = poster::view(&self.model, id, cx);
            v_flex()
                .id(("continue", id.0 as usize))
                .w(px(120.))
                .flex_none()
                .gap_1()
                .p_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|card| card.bg(cx.theme().table_hover))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(170.))
                        .rounded_md()
                        .overflow_hidden()
                        .child(poster)
                        .child(
                            div()
                                .absolute()
                                .top_1()
                                .left_1()
                                .px_2()
                                .rounded_full()
                                .text_xs()
                                .font_semibold()
                                .bg(style::badge_on_image(cx))
                                .text_color(style::accent(cx))
                                .child(t!("badge-new", count = new)),
                        ),
                )
                .child(div().text_sm().h(px(42.)).line_clamp(2).child(title))
                .when(configured, |card| {
                    let label = match available {
                        Some(true) => t!("inspector-play-episode", episode = next),
                        Some(false) => t!("home-missing", episode = next),
                        None => t!("home-find", episode = next),
                    };
                    card.child(
                        Button::new(("play-card", id.0 as usize))
                            .small()
                            .w_full()
                            .when(available == Some(true), |b| b.primary())
                            .label(label)
                            .tooltip(t!("home-find-tip", episode = next))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.model.update(cx, |m, cx| m.play_episode(id, next, cx));
                            })),
                    )
                })
                .when(!configured, |card| {
                    card.child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(t!("home-next-episode", episode = next)),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| this.open(id, window, cx)))
        });
        // Built now: the rest of this section needs `cx` again.
        let cards: Vec<_> = cards.collect();
        let empty = cards.is_empty();

        // The handle holds what the last paint measured; a resize or new
        // cards can change it after this render, so look again next frame
        // and render once more only if it moved.
        let offset = self.strip.offset();
        let max = self.strip.max_offset().x;
        cx.on_next_frame(window, move |this, _, cx| {
            if this.strip.offset() != offset || this.strip.max_offset().x != max {
                cx.notify();
            }
        });
        // Half a pixel of slack: offsets are fractional after scrolling.
        let more_left = offset.x < px(-0.5);
        let more_right = offset.x > -max + px(0.5);
        let fade = |to_right: bool| {
            let bg = cx.theme().background;
            let (from, to) = (bg.opacity(0.), bg);
            let (start, end) = if to_right { (from, to) } else { (to, from) };
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(56.))
                .when(to_right, |d| d.right_0())
                .when(!to_right, |d| d.left_0())
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(start, 0.),
                    linear_color_stop(end, 1.),
                ))
        };
        let arrows = (more_left || more_right).then(|| {
            h_flex()
                .gap_1()
                .child(
                    Button::new("continue-back")
                        .icon(IconName::ChevronLeft)
                        .xsmall()
                        .ghost()
                        .disabled(!more_left)
                        .on_click(cx.listener(|this, _, _, cx| this.scroll_strip(false, cx))),
                )
                .child(
                    Button::new("continue-forward")
                        .icon(IconName::ChevronRight)
                        .xsmall()
                        .ghost()
                        .disabled(!more_right)
                        .on_click(cx.listener(|this, _, _, cx| this.scroll_strip(true, cx))),
                )
        });
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(div().font_semibold().child(t!("home-continue")))
                    .when(folders && !empty, |row| {
                        row.child(
                            Button::new("check-files")
                                .small()
                                .ghost()
                                .label(if scanning {
                                    t!("library-reading")
                                } else {
                                    t!("menu-scan")
                                })
                                .disabled(scanning)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.model.update(cx, |m, cx| m.scan_library(cx))
                                })),
                        )
                    })
                    .child(div().flex_1())
                    .children(arrows),
            )
            .when(empty, |section| {
                section.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("home-up-to-date")),
                )
            })
            .child(
                div()
                    .relative()
                    .child(
                        h_flex()
                            .id("continue-strip")
                            .gap_3()
                            .overflow_x_scroll()
                            .track_scroll(&self.strip)
                            // Scrolling by wheel or touchpad moves the edges
                            // too, which this view only learns by rendering.
                            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                            .children(cards),
                    )
                    .when(more_left, |strip| strip.child(fade(false)))
                    .when(more_right, |strip| strip.child(fade(true))),
            )
    }

    fn render_schedule(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tz = TimeZone::system();
        let days = airing_schedule(self.model.read(cx).state(), Timestamp::now(), &tz, 7);
        let muted = cx.theme().muted_foreground;
        let empty = days.iter().all(|day| day.airings.is_empty());
        let day_sections = upcoming(days).map(|(i, day)| {
            let name = match i {
                0 => t!("home-today"),
                1 => t!("home-tomorrow"),
                _ => format::weekday(day.date),
            };
            let date = format::day_month(day.date);

            let rows =
                day.airings.into_iter().map(|airing| {
                    let state = self.model.read(cx).state();
                    let id = airing.anime_id;
                    let title: SharedString = state.title(id).into();
                    let total = state
                        .anime
                        .get(&id)
                        .and_then(|a| a.episode_count)
                        .map_or(String::new(), |n| n.to_string());
                    let behind = shiori_app::list_view::new_episodes(
                        state.anime.get(&id),
                        state.entries.get(&id),
                    );
                    let time = airing
                        .time
                        .to_zoned_datetime(tz.clone())
                        .strftime("%H:%M")
                        .to_string();
                    let poster = poster::view(&self.model, id, cx);
                    h_flex()
                        .id(("airing", id.0 as usize))
                        .gap_3()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|row| row.bg(cx.theme().table_hover))
                        .child(
                            div()
                                .w(px(44.))
                                .flex_none()
                                .text_xs()
                                .text_color(muted)
                                .child(time),
                        )
                        .child(
                            div()
                                .w(px(26.))
                                .h(px(36.))
                                .flex_none()
                                .rounded_sm()
                                .overflow_hidden()
                                .child(poster),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(div().text_sm().truncate().child(title))
                                .child(div().text_xs().text_color(muted).child(
                                    if total.is_empty() {
                                        t!("home-episode", episode = airing.episode)
                                    } else {
                                        t!(
                                            "home-episode-of",
                                            episode = airing.episode,
                                            total = &total
                                        )
                                    },
                                )),
                        )
                        .when(behind > 0, |row| {
                            row.child(
                                div()
                                    .px_2()
                                    .rounded_full()
                                    .text_xs()
                                    .font_semibold()
                                    .bg(style::accent_soft(cx))
                                    .text_color(style::accent(cx))
                                    .child(t!("home-catch-up", count = behind)),
                            )
                        })
                        .on_click(cx.listener(move |this, _, window, cx| this.open(id, window, cx)))
                });
            v_flex()
                .gap_1()
                .child(
                    h_flex()
                        .gap_2()
                        .items_baseline()
                        .child(div().text_sm().font_semibold().child(name))
                        .child(div().text_xs().text_color(muted).child(date)),
                )
                .children(rows)
        });
        v_flex()
            .gap_3()
            .max_w(px(640.))
            .child(div().font_semibold().child(t!("home-airing-week")))
            .when(empty, |section| {
                section.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("home-nothing-airing")),
                )
            })
            .children(day_sections)
    }
}

impl Render for HomePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let today = format::long_date(jiff::ZonedDateTime::now().date());
        v_flex()
            .id("home")
            .size_full()
            .overflow_y_scroll()
            .px_4()
            .pt_3()
            .pb_6()
            .gap_5()
            .child(
                h_flex()
                    .gap_2()
                    .items_baseline()
                    .child(div().text_lg().font_semibold().child(t!("home-title")))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(today),
                    ),
            )
            .child(self.render_continue(window, cx))
            .child(self.render_schedule(cx))
    }
}
