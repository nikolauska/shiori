//! The anime list page: the user's list, filtered by status, title and the
//! quick filter chips.

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, div, prelude::*,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _, h_flex, v_flex};
use shiori_app::t;
use shiori_core::entry::is_in_list;
use shiori_core::{AnimeId, ListStatus};

use shiori_app::list_view::{Chip, list_rows};
use shiori_app::state::AppEvent;

use crate::ui::ToggleInspector;
use crate::ui::anime_view::{self, AnimeView, Place};
use crate::ui::format;
use crate::ui::icons::AppIcon;
use crate::ui::model::Model;

fn show_episode(scanning: bool, available: Option<bool>) -> bool {
    scanning || available == Some(true)
}

pub struct ListPage {
    ready_only: bool,
    generation: u64,
    model: Entity<Model>,
    view: Entity<AnimeView>,
    filter: Entity<InputState>,
    status: Option<ListStatus>,
    chip: Chip,
    /// How many anime each chip would show, in `Chip::ALL` order.
    chip_counts: [usize; 4],
    _subscriptions: Vec<Subscription>,
}

impl ListPage {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let view = cx.new(|cx| AnimeView::new(model.clone(), Place::AnimeList, window, cx));
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder(t!("list-filter")));
        let subscriptions = vec![
            cx.observe(&model, |this, model, cx| {
                let library = &model.read(cx).library;
                if library.generation != this.generation && !library.scanning {
                    this.generation = library.generation;
                    if model.read(cx).state().settings.library_folders.is_empty() {
                        this.ready_only = false;
                    }
                    this.refresh(cx);
                } else if library.scanning {
                    cx.notify();
                }
            }),
            cx.subscribe(&model, |this, _, event: &AppEvent, cx| {
                // Only changes to the data can change which rows are shown;
                // a poster arriving does not.
                if matches!(
                    event,
                    AppEvent::EntryUpdated(_)
                        | AppEvent::EntryDeleted(_)
                        | AppEvent::AnimeUpdated(_)
                        | AppEvent::AnimeDeleted { .. }
                        | AppEvent::AnimeSettingsUpdated(_)
                        | AppEvent::ListFetched
                        | AppEvent::ListReplaced
                        | AppEvent::SettingsChanged
                ) {
                    this.update_rows(cx);
                }
            }),
            cx.subscribe(&filter, |this, _, event, cx| {
                if let InputEvent::Change = event {
                    this.refresh(cx);
                }
            }),
        ];
        let mut page = Self {
            ready_only: false,
            generation: 0,
            model,
            view,
            filter,
            status: Some(ListStatus::Watching),
            chip: Chip::All,
            chip_counts: [0; 4],
            _subscriptions: subscriptions,
        };
        page.refresh(cx);
        page
    }

    pub fn set_status(&mut self, status: Option<ListStatus>, cx: &mut Context<Self>) {
        if self.status != status {
            self.status = status;
            self.ready_only = false;
            // A chip picked for one status rarely means anything for another.
            self.chip = Chip::All;
            self.refresh(cx);
        }
    }

    pub fn reveal(&mut self, id: AnimeId, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.read(cx).row_ids(cx).contains(&id) {
            return;
        }
        // Keep useful filters unless they hide the show opened from elsewhere.
        self.filter
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.set_chip(Chip::All, cx);
    }

    fn set_chip(&mut self, chip: Chip, cx: &mut Context<Self>) {
        self.ready_only = false;
        self.chip = chip;
        self.refresh(cx);
    }

    /// The rows for the current status, filter and chip, and the chip
    /// counts.
    fn compute_rows(&mut self, cx: &mut Context<Self>) -> Vec<AnimeId> {
        let filter = self.filter.read(cx).value().to_string();
        let state = self.model.read(cx).state();
        let today = format::today_in_japan();
        let model = self.model.read(cx);
        let rows = list_rows(state, self.status, &filter, Default::default());
        let count = |chip: Chip| {
            rows.iter()
                .filter(|&&id| chip.matches(state, id, today))
                .count()
        };
        self.chip_counts = Chip::ALL.map(count);
        rows.into_iter()
            .filter(|&id| {
                self.chip.matches(state, id, today)
                    && (!self.ready_only
                        || show_episode(model.library.scanning, model.next_available(id)))
            })
            .collect()
    }

    /// Rebuilds and sorts the rows: for a new status, filter, chip or sort.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let rows = self.compute_rows(cx);
        self.view.update(cx, |view, cx| view.set_rows(rows, cx));
        cx.notify();
    }

    /// Follows a change to the data without moving rows around. A row that
    /// jumped away right after "+1" would put another anime's "+1" under
    /// the mouse, so rows keep their place and stay while they are still in
    /// this status; only anime new to the list are added, at the end.
    fn update_rows(&mut self, cx: &mut Context<Self>) {
        if self.ready_only {
            self.refresh(cx);
            return;
        }
        let fresh = self.compute_rows(cx);
        let state = self.model.read(cx).state();
        let status = self.status;
        let still_here = |id: &AnimeId| {
            state
                .entries
                .get(id)
                .is_some_and(|e| is_in_list(Some(e)) && status.is_none_or(|s| e.status == s))
        };
        let shown = self.view.read(cx).row_ids(cx);
        let mut rows: Vec<AnimeId> = shown.iter().copied().filter(still_here).collect();
        rows.extend(fresh.into_iter().filter(|id| !shown.contains(id)));
        self.view.update(cx, |view, cx| view.replace_rows(rows, cx));
        cx.notify();
    }
}

impl Render for ListPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heading = self
            .status
            .map_or_else(|| t!("list-title"), format::status_label);
        let count = self.view.read(cx).rows(cx);
        let model = self.model.read(cx);
        let scanning = model.library.scanning;
        let ready = (self.status == Some(ListStatus::Watching)
            && !model.state().settings.library_folders.is_empty())
        .then(|| {
            Button::new("ready")
                .small()
                .rounded_full()
                .label(if scanning {
                    t!("library-reading")
                } else {
                    t!("list-ready")
                })
                .when(self.ready_only, |b| b.primary())
                .when(!self.ready_only, |b| b.outline())
                .disabled(scanning)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.chip = Chip::All;
                    this.ready_only = !this.ready_only;
                    if this.ready_only {
                        this.model.update(cx, |m, cx| m.scan_library_once(cx));
                    }
                    this.refresh(cx);
                }))
        });
        let chips = Chip::ALL.iter().zip(self.chip_counts).map(|(&chip, n)| {
            let label = match chip {
                Chip::All => chip.label().to_owned(),
                _ => format!("{} · {n}", chip.label()),
            };
            Button::new(chip.label())
                .small()
                .rounded_full()
                .label(label)
                .when(!self.ready_only && chip == self.chip, |b| b.primary())
                .when(self.ready_only || chip != self.chip, |b| b.outline())
                // An empty chip is still shown so the row does not jump
                // around, but there is nothing to pick.
                .disabled(n == 0 && chip != Chip::All)
                .on_click(cx.listener(move |this, _, _, cx| this.set_chip(chip, cx)))
        });
        v_flex()
            .size_full()
            .child(
                h_flex()
                    .gap_2()
                    .px_4()
                    .pt_3()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(heading),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(count.to_string()),
                    )
                    .child(div().flex_1())
                    .child(div().w_48().child(Input::new(&self.filter).small()))
                    .child(anime_view::sort_menu(&self.view, cx))
                    .child(anime_view::mode_switcher(&self.view, cx))
                    .child(
                        Button::new("toggle-inspector")
                            .small()
                            .ghost()
                            .icon(Icon::new(AppIcon::PanelRight))
                            .tooltip(t!("list-toggle-inspector"))
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(ToggleInspector), cx)
                            }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .px_4()
                    .py_2()
                    .flex_wrap()
                    .children(chips)
                    .children(ready),
            )
            .child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}

#[test]
fn ready_filter_never_hides_unchecked_shows_during_a_scan() {
    assert!(show_episode(true, None));
    assert!(show_episode(false, Some(true)));
    assert!(!show_episode(false, Some(false)));
    assert!(!show_episode(false, None));
}
