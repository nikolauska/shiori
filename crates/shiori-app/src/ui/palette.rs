//! The command palette (Ctrl+K, decision I45): one box for finding an anime
//! in the list, running an app action, or searching the service.
//!
//! The palette only says what was picked; the main window runs it. Running
//! commands by dispatching key actions would depend on where focus lands
//! once the overlay closes, and app-wide bindings do nothing without focus.

use gpui::{
    Action, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement as _, Styled, Subscription,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::kbd::Kbd;
use gpui_component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use shiori_core::AnimeId;
use shiori_core::entry::is_in_list;

use shiori_app::palette::list_matches;

use super::model::Model;
use super::{About, PlayRandom, ShowShortcuts, Synchronize, ToggleInspector, Undo, format, poster};

gpui::actions!(palette, [SelectPrevious, SelectNext]);

pub const CONTEXT: &str = "Palette";

/// List matches shown at most; more would push the actions out of sight.
const LIST_LIMIT: usize = 6;

/// What the user picked, for the main window to run.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    OpenAnime(AnimeId),
    PlayNext(AnimeId),
    Increment(AnimeId),
    OpenFolder(AnimeId),
    Search(String),
    Synchronize,
    PlayRandom,
    ToggleInspector,
    Undo,
    Shortcuts,
    Settings,
    ScanLibrary,
    AddFolder,
    ExportMarkdown,
    ExportMalXml,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Group {
    List,
    Anime,
    Actions,
    Search,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Group::List => "In your list",
            Group::Anime => "For the first match",
            Group::Actions => "Actions",
            Group::Search => "Search",
        }
    }
}

struct Item {
    group: Group,
    label: SharedString,
    detail: Option<SharedString>,
    /// The action whose key binding is shown beside the item, if any.
    key: Option<Box<dyn Action>>,
    command: Command,
}

/// A menu action: its label, the action whose key it shows, what it runs.
type MenuAction = (&'static str, Option<Box<dyn Action>>, Command);

/// The app menu's actions, in its order. Labels are matched word by word.
fn menu_actions(model: &Model) -> Vec<MenuAction> {
    let state = model.state();
    let mut actions: Vec<MenuAction> = vec![
        (
            "Synchronize",
            Some(Box::new(Synchronize)),
            Command::Synchronize,
        ),
        // No "Play next episode": it plays the selected anime, which the
        // palette knows nothing about. The first match's own item does it.
        (
            "Play random anime",
            Some(Box::new(PlayRandom)),
            Command::PlayRandom,
        ),
        (
            "Undo the last list edit",
            Some(Box::new(Undo)),
            Command::Undo,
        ),
        (
            "Show or hide the inspector",
            Some(Box::new(ToggleInspector)),
            Command::ToggleInspector,
        ),
        ("Scan available episodes", None, Command::ScanLibrary),
        ("Add library folder", None, Command::AddFolder),
        (
            "Export anime list as Markdown",
            None,
            Command::ExportMarkdown,
        ),
    ];
    // Offered only where the menu offers it.
    if state.catalog_service() == shiori_core::ServiceId::MyAnimeList {
        actions.push((
            "Export anime list as MyAnimeList XML",
            None,
            Command::ExportMalXml,
        ));
    }
    actions.extend([
        (
            "Keyboard shortcuts",
            Some(Box::new(ShowShortcuts) as Box<dyn Action>),
            Command::Shortcuts,
        ),
        ("Settings", None, Command::Settings),
        (
            "About",
            Some(Box::new(About) as Box<dyn Action>),
            Command::About,
        ),
    ]);
    actions
}

pub struct Palette {
    model: Entity<Model>,
    input: Entity<InputState>,
    items: Vec<Item>,
    selected: usize,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<Command> for Palette {}

impl Palette {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let service = model.read(cx).state().catalog_service().name();
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(format!(
                "Find in your list, run an action, or search {service}"
            ))
        });
        let subscriptions = vec![
            cx.subscribe_in(&input, window, |this, input, event, _, cx| match event {
                InputEvent::Change => {
                    let text = input.read(cx).value().to_string();
                    this.rebuild(&text, cx);
                }
                InputEvent::PressEnter { .. } => this.run(this.selected, cx),
                _ => {}
            }),
        ];
        let mut palette = Self {
            model,
            input,
            items: Vec::new(),
            selected: 0,
            _subscriptions: subscriptions,
        };
        palette.rebuild("", cx);
        palette
    }

    /// The text box, to focus once the overlay is up.
    pub fn input(&self) -> Entity<InputState> {
        self.input.clone()
    }

    fn rebuild(&mut self, text: &str, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let state = model.state();
        let query = text.trim();
        let mut items = Vec::new();

        let found = list_matches(state, query, LIST_LIMIT);
        for &id in &found {
            let detail = state.entries.get(&id).map(|entry| {
                let total = state
                    .anime
                    .get(&id)
                    .and_then(|a| a.episode_count)
                    .map_or("?".to_owned(), |n| n.to_string());
                format!(
                    "{} · {}/{}",
                    format::status_label(entry.status),
                    entry.watched_episodes,
                    total
                )
            });
            items.push(Item {
                group: Group::List,
                label: state.title(id).into(),
                detail: detail.map(Into::into),
                key: None,
                command: Command::OpenAnime(id),
            });
        }
        // The first match is most likely the one meant; what is usually done
        // with an anime is offered right away, without opening it first.
        if let Some(&id) = found.first() {
            let title = state.title(id);
            let entry = state.entries.get(&id).filter(|e| is_in_list(Some(e)));
            let count = state.anime.get(&id).and_then(|a| a.episode_count);
            if let Some(entry) = entry {
                let next = entry.watched_episodes + 1;
                let more = count.is_none_or(|n| next <= n);
                items.push(Item {
                    group: Group::Anime,
                    label: format!("Play episode {next} of {title}").into(),
                    detail: None,
                    key: None,
                    command: Command::PlayNext(id),
                });
                if more {
                    items.push(Item {
                        group: Group::Anime,
                        label: format!("Mark episode {next} of {title} watched").into(),
                        detail: None,
                        key: None,
                        command: Command::Increment(id),
                    });
                }
            }
            items.push(Item {
                group: Group::Anime,
                label: format!("Open the folder of {title}").into(),
                detail: None,
                key: None,
                command: Command::OpenFolder(id),
            });
        }

        // Every word has to appear, so "exp mark" finds the Markdown export.
        let words: Vec<String> = query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        for (label, key, command) in menu_actions(model) {
            let lower = label.to_lowercase();
            if words.iter().all(|w| lower.contains(w.as_str())) {
                items.push(Item {
                    group: Group::Actions,
                    label: label.into(),
                    detail: None,
                    key,
                    command,
                });
            }
        }

        if !query.is_empty() {
            let service = state.catalog_service().name();
            items.push(Item {
                group: Group::Search,
                label: format!("Search {service} for \"{query}\"").into(),
                detail: None,
                key: None,
                command: Command::Search(query.to_owned()),
            });
        }
        self.items = items;
        self.selected = 0;
        cx.notify();
    }

    fn run(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.items.get(ix) {
            cx.emit(item.command.clone());
        }
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        if self.items.is_empty() {
            return;
        }
        let len = self.items.len() as isize;
        self.selected = (self.selected as isize + by).rem_euclid(len) as usize;
        cx.notify();
    }
}

impl Render for Palette {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let active = cx.theme().list_active;
        let mut last_group = None;
        let mut rows = Vec::with_capacity(self.items.len() * 2);
        for (ix, item) in self.items.iter().enumerate() {
            if last_group != Some(item.group) {
                last_group = Some(item.group);
                rows.push(
                    div()
                        .px_3()
                        .pt_2()
                        .pb_1()
                        .text_xs()
                        .font_semibold()
                        .text_color(muted)
                        .child(item.group.title())
                        .into_any_element(),
                );
            }
            let poster = match item.command {
                Command::OpenAnime(id) => Some(
                    div()
                        .w(px(22.))
                        .h(px(31.))
                        .flex_none()
                        .rounded_sm()
                        .overflow_hidden()
                        .child(poster::view(&self.model, id, cx)),
                ),
                _ => None,
            };
            let key = item
                .key
                .as_ref()
                .and_then(|action| Kbd::binding_for_action(action.as_ref(), None, window));
            rows.push(
                h_flex()
                    .id(("palette-item", ix))
                    .gap_2()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(ix == self.selected, |row| row.bg(active))
                    .hover(|row| row.bg(cx.theme().list_hover))
                    .children(poster)
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(div().text_sm().truncate().child(item.label.clone()))
                            .children(item.detail.clone().map(|detail| {
                                div().text_xs().text_color(muted).flex_none().child(detail)
                            })),
                    )
                    .children(key)
                    .on_click(cx.listener(move |this, _, _, cx| this.run(ix, cx)))
                    .into_any_element(),
            );
        }
        v_flex()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step(1, cx)))
            .gap_1()
            .child(
                Input::new(&self.input)
                    .prefix(Icon::new(IconName::Search).small().text_color(muted)),
            )
            .child(
                v_flex()
                    .id("palette-items")
                    .max_h(window.viewport_size().height * 0.6)
                    .overflow_y_scroll()
                    .pb_1()
                    .children(rows),
            )
    }
}
