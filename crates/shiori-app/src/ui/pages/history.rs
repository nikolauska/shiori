//! The history page: watched episodes, newest first, and the sync queue.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div,
};
use gpui::{InteractiveElement as _, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use gpui_component::table::{Column, DataTable, TableDelegate, TableEvent, TableState};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use shiori_app::t;
use shiori_core::{AnimeId, Fields, HistoryItem, QueueItem};

use crate::ui::icons::AppIcon;
use crate::ui::model::Model;
use crate::ui::{actions, inspector, widgets};

fn time_label(time: jiff::Timestamp) -> String {
    time.to_zoned_datetime(jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

fn is_finale(episode: u32, total: Option<u32>) -> bool {
    episode > 0 && total == Some(episode)
}

fn progress(episode: u32, total: Option<u32>) -> (String, bool) {
    let finale = is_finale(episode, total);
    let prefix = if finale { "✓ " } else { "" };
    let count = total
        .filter(|&n| n > 0)
        .map_or_else(|| "?".into(), |n| n.to_string());
    (format!("{prefix}{episode} / {count}"), finale)
}

pub struct HistoryDelegate {
    finales_only: bool,
    finale_count: usize,
    model: Entity<Model>,
    rows: Vec<HistoryItem>,
}

impl HistoryDelegate {
    fn rebuild(&mut self, cx: &App) {
        let state = self.model.read(cx).state();
        let mut rows = state.history.clone();
        self.finale_count = 0;
        rows.retain(|item| {
            let total = state
                .anime
                .get(&item.anime_id)
                .and_then(|a| a.episode_count);
            let finale = is_finale(item.episode, total);
            self.finale_count += usize::from(finale);
            !self.finales_only || finale
        });
        // Ids grow with every insert, so they order items that share a time.
        rows.sort_by_key(|item| std::cmp::Reverse((item.time, item.id)));
        self.rows = rows;
    }
}

impl TableDelegate for HistoryDelegate {
    fn columns_count(&self, _: &App) -> usize {
        4
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("title", t!("history-column-title")).width(gpui::px(280.)),
            1 => Column::new("progress", t!("column-progress")).width(gpui::px(120.)),
            2 => Column::new("details", t!("history-column-details")).width(gpui::px(225.)),
            _ => Column::new("time", t!("history-column-time")).width(gpui::px(160.)),
        }
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        if col_ix == 1
            && let Some(item) = self.rows.get(row_ix)
        {
            // The list may have advanced since this history entry was recorded.
            let total = self
                .model
                .read(cx)
                .state()
                .anime
                .get(&item.anime_id)
                .and_then(|a| a.episode_count)
                .filter(|&n| n > 0);
            let (label, finale) = progress(item.episode, total);
            return v_flex()
                .w_full()
                .text_xs()
                .when(finale, |cell| cell.text_color(crate::ui::style::accent(cx)))
                .child(label)
                .when_some(total, |cell, n| {
                    cell.child(widgets::progress_bar(item.episode as f32 / n as f32, cx))
                });
        }
        div()
            .truncate()
            .child(self.cell_label(row_ix, col_ix, cx).unwrap_or_default())
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        if self.finales_only {
            return div().child(t!("history-no-finales")).into_any_element();
        }
        widgets::empty_state(
            AppIcon::Clock,
            t!("history-empty"),
            t!("history-empty-line"),
            None,
            cx,
        )
        .into_any_element()
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        let item = self.rows.get(row_ix)?;
        let text = match col_ix {
            0 => self.model.read(cx).state().title(item.anime_id),
            1 => {
                let total = self
                    .model
                    .read(cx)
                    .state()
                    .anime
                    .get(&item.anime_id)
                    .and_then(|a| a.episode_count);
                progress(item.episode, total).0
            }
            2 => match item.previous {
                Some(before) => {
                    let source = item.player.as_ref().map_or_else(
                        || t!("history-manual"),
                        |player| t!("history-player", player = player),
                    );
                    format!("{before} → {} · {source}", item.episode)
                }
                None => t!("history-episode", episode = item.episode),
            },
            _ => time_label(item.time),
        };
        Some(text.into())
    }

    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: PopupMenu,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> PopupMenu {
        let Some(item) = self.rows.get(row_ix).cloned() else {
            return menu;
        };
        let model = self.model.clone();
        let m = model.clone();
        menu.item(
            PopupMenuItem::new(t!("menu-details"))
                .on_click(move |_, window, cx| inspector::open(&m, item.anime_id, window, cx)),
        )
        .item(
            PopupMenuItem::new(t!("menu-remove")).on_click(move |_, window, cx| {
                let model = model.clone();
                actions::confirm(
                    t!("history-remove-title"),
                    String::new(),
                    t!("remove-one"),
                    actions::Risk::Danger,
                    window,
                    cx,
                    move |cx| model.update(cx, |model, cx| model.remove_history(item.id, cx)),
                );
            }),
        )
    }
}

/// What a queue item will send, in words.
fn queue_label(item: &QueueItem) -> String {
    if item.is_delete() {
        return t!("queue-delete");
    }
    let names = [
        (Fields::EPISODE, "episode"),
        (Fields::SCORE, "score"),
        (Fields::STATUS, "status"),
        (Fields::REWATCHING, "rewatching"),
        (Fields::REWATCHED_TIMES, "rewatched"),
        (Fields::DATE_STARTED, "started"),
        (Fields::DATE_COMPLETED, "completed"),
        (Fields::NOTES, "notes"),
    ];
    let changed: Vec<String> = names
        .iter()
        .filter(|(field, _)| item.dirty.contains(*field))
        .map(|(_, name)| t!("queue-field", field = *name))
        .collect();
    t!("queue-update", fields = changed.join(", "))
}

pub struct QueueDelegate {
    model: Entity<Model>,
    rows: Vec<QueueItem>,
}

impl QueueDelegate {
    fn rebuild(&mut self, cx: &App) {
        let state = self.model.read(cx).state();
        self.rows = state.queue.items().into_iter().cloned().collect();
    }
}

impl TableDelegate for QueueDelegate {
    fn columns_count(&self, _: &App) -> usize {
        4
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("title", t!("history-column-anime")).width(gpui::px(300.)),
            1 => Column::new("what", t!("history-column-changes")).width(gpui::px(220.)),
            2 => Column::new("retries", t!("history-column-retries")).width(gpui::px(70.)),
            _ => Column::new("error", t!("history-column-error")).width(gpui::px(300.)),
        }
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .truncate()
            .child(self.cell_label(row_ix, col_ix, cx).unwrap_or_default())
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        widgets::empty_state(
            AppIcon::CircleCheck,
            t!("queue-empty"),
            t!("queue-empty-line"),
            None,
            cx,
        )
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        let item = self.rows.get(row_ix)?;
        let text = match col_ix {
            0 => self.model.read(cx).state().title(item.anime_id),
            1 => queue_label(item),
            2 => item.retry_count.to_string(),
            _ => item.last_error.clone().unwrap_or_default(),
        };
        Some(text.into())
    }
}

pub struct HistoryPage {
    model: Entity<Model>,
    history: Entity<TableState<HistoryDelegate>>,
    queue: Entity<TableState<QueueDelegate>>,
    _subscriptions: Vec<Subscription>,
}

impl HistoryPage {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let history = cx.new(|cx| {
            let delegate = HistoryDelegate {
                finales_only: false,
                finale_count: 0,
                model: model.clone(),
                rows: Vec::new(),
            };
            TableState::new(delegate, window, cx)
                .col_movable(false)
                .sortable(false)
        });
        let queue = cx.new(|cx| {
            let delegate = QueueDelegate {
                model: model.clone(),
                rows: Vec::new(),
            };
            TableState::new(delegate, window, cx)
                .col_movable(false)
                .sortable(false)
        });
        let subscriptions = vec![
            cx.observe(&model, |this, _, cx| this.refresh(cx)),
            cx.subscribe_in(&history, window, |this, table, event, window, cx| {
                if let TableEvent::DoubleClickedRow(row) = event
                    && let Some(id) = table.read(cx).delegate().rows.get(*row).map(|i| i.anime_id)
                {
                    inspector::open(&this.model, id, window, cx);
                }
            }),
            cx.subscribe_in(&queue, window, |this, table, event, window, cx| {
                if let TableEvent::DoubleClickedRow(row) = event {
                    let id: Option<AnimeId> =
                        table.read(cx).delegate().rows.get(*row).map(|i| i.anime_id);
                    if let Some(id) = id {
                        inspector::open(&this.model, id, window, cx);
                    }
                }
            }),
        ];
        let mut page = Self {
            model,
            history,
            queue,
            _subscriptions: subscriptions,
        };
        page.refresh(cx);
        page
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.history.update(cx, |table, cx| {
            table.delegate_mut().rebuild(cx);
            cx.notify();
        });
        self.queue.update(cx, |table, cx| {
            table.delegate_mut().rebuild(cx);
            cx.notify();
        });
    }

    fn clear_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        actions::confirm(
            t!("history-clear-title"),
            t!("history-clear-detail"),
            t!("history-clear"),
            actions::Risk::Danger,
            window,
            cx,
            move |cx| model.update(cx, |model, cx| model.clear_history(cx)),
        );
    }

    fn clear_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let service = model.read(cx).service_name();
        actions::confirm(
            t!("queue-clear-title"),
            t!("queue-clear-detail", service = service),
            t!("queue-clear"),
            actions::Risk::Danger,
            window,
            cx,
            move |cx| model.update(cx, |model, cx| model.clear_queue(cx)),
        );
    }
}

fn heading(
    title: String,
    count: usize,
    button: impl IntoElement,
    cx: &mut Context<HistoryPage>,
) -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(div().text_lg().child(title))
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(count.to_string()),
        )
        .child(div().flex_1())
        .child(button)
}

impl Render for HistoryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let delegate = self.history.read(cx).delegate();
        let history_count = self.model.read(cx).state().history.len();
        let filters = h_flex().gap_1().children(
            [
                ("all-history", false, t!("chip-all")),
                (
                    "finales",
                    true,
                    format!("{} · {}", t!("history-finales"), delegate.finale_count),
                ),
            ]
            .into_iter()
            .map(|(id, only, label)| {
                widgets::chip(label, delegate.finales_only == only, cx)
                    .id(id)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.history.update(cx, |table, cx| {
                            table.clear_selection(cx);
                            table.delegate_mut().finales_only = only;
                            table.delegate_mut().rebuild(cx);
                            cx.notify();
                        });
                        cx.notify();
                    }))
            }),
        );
        let queue_count = self.queue.read(cx).delegate().rows.len();
        // A local list never queues anything.
        let local = self.model.read(cx).state().is_local();
        let model = self.model.read(cx);
        let action = if let Some(label) = model.undo.redo_label(model.state()) {
            Some((
                t!("status-undone", action = label),
                Button::new("redo-progress")
                    .label(t!("history-redo"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.redo_history(cx))
                    })),
            ))
        } else {
            model.undo.history_undo(model.state()).map(|id| {
                let button = Button::new("undo-progress")
                    .label(t!("main-undo"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| {
                            if m.undo.history_undo(m.state()) == Some(id) {
                                m.undo(cx);
                            }
                        })
                    }));
                (
                    model.undo.last_label().unwrap_or_default().to_owned(),
                    button,
                )
            })
        };
        let clear_history = Button::new("clear-history")
            .ghost()
            .label(t!("history-clear-button"))
            .on_click(cx.listener(|this, _, window, cx| this.clear_history(window, cx)));
        let clear_queue = Button::new("clear-queue")
            .ghost()
            .label(t!("queue-clear-button"))
            .on_click(cx.listener(|this, _, window, cx| this.clear_queue(window, cx)));
        v_flex()
            .size_full()
            .p_3()
            .gap_2()
            .child(heading(
                t!("history-title"),
                history_count,
                filters.child(clear_history),
                cx,
            ))
            .when_some(action, |page, (label, button)| {
                page.child(
                    h_flex()
                        .gap_2()
                        .child(div().min_w_0().truncate().text_sm().child(label))
                        .child(button),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(DataTable::new(&self.history).stripe(true)),
            )
            .when(!local, |page| {
                page.child(heading(t!("queue-title"), queue_count, clear_queue, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(DataTable::new(&self.queue).stripe(true)),
                    )
            })
    }
}

#[test]
fn history_progress_marks_only_the_known_last_episode() {
    assert_eq!(progress(11, Some(12)), ("11 / 12".into(), false));
    assert_eq!(progress(12, Some(12)), ("✓ 12 / 12".into(), true));
    assert_eq!(progress(13, Some(12)), ("13 / 12".into(), false));
    assert_eq!(progress(5, None), ("5 / ?".into(), false));
    assert_eq!(progress(0, Some(0)), ("0 / ?".into(), false));
}
