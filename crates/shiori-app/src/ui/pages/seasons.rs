//! Seasonal discovery. Sorting and filters run on the whole season, before
//! the display limit, so a less popular match is never hidden on another page.
use crate::ui::{format, inspector, model::Model, poster, style};
use gpui::{AnyElement, Context, Entity, EventEmitter, Subscription, Window, div, prelude::*, px};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use shiori_app::{state::AppEvent, t};
use shiori_core::{
    AiringStatus, AnimeType, ListEntry, ListStatus, Season, SeasonName, ServiceId,
    entry::is_in_list,
};
use shiori_sync::anilist::SeasonItem;
use std::collections::{BTreeMap, BTreeSet};

const PAGE: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    Details,
    Wide,
    Shortlist,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Popularity,
    Trending,
    Score,
    Premiere,
    Next,
    Title,
    Favorites,
}
impl Sort {
    fn label(self) -> String {
        match self {
            Self::Popularity => t!("season-popular"),
            Self::Trending => t!("season-trending"),
            Self::Score => t!("season-average"),
            Self::Premiere => t!("season-premiere"),
            Self::Next => t!("link-next-episode"),
            Self::Title => t!("column-title"),
            Self::Favorites => t!("season-favorites"),
        }
    }
    fn descending(self) -> bool {
        !matches!(self, Self::Title | Self::Premiere | Self::Next)
    }
    fn value(self, item: &SeasonItem) -> Option<i64> {
        let a = &item.anime;
        match self {
            Self::Popularity => Some(a.popularity_rank.into()),
            Self::Trending => item.trending.map(i64::from),
            Self::Score => (a.score > 0.).then(|| (a.score * 10.).round() as i64),
            Self::Premiere => {
                let d = a.date_started;
                (d.year > 0).then(|| {
                    i64::from(d.year) * 10000 + i64::from(d.month) * 100 + i64::from(d.day)
                })
            }
            Self::Next => a.next_episode_time.map(|t| t.as_second()),
            Self::Title => None,
            Self::Favorites => item.favorites.map(i64::from),
        }
    }
}
fn compare<T: Ord>(a: Option<T>, b: Option<T>, desc: bool) -> std::cmp::Ordering {
    // Unknown scores and unscheduled episodes belong last in either direction.
    match (a, b) {
        (Some(a), Some(b)) if desc => b.cmp(&a),
        (Some(a), Some(b)) => a.cmp(&b),
        (a, b) => b.is_some().cmp(&a.is_some()),
    }
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Membership {
    #[default]
    All,
    Absent,
    Maybe,
    Planned,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Series {
    #[default]
    All,
    New,
    Sequel,
    Followed,
}
#[derive(Default)]
struct Filters {
    kind: Option<AnimeType>,
    status: Option<AiringStatus>,
    membership: Membership,
    series: Series,
    // true includes the genre, false excludes it.
    genres: BTreeMap<String, bool>,
}
impl Filters {
    fn cycle(&mut self, g: String) {
        match self.genres.remove(&g) {
            None => {
                self.genres.insert(g, true);
            }
            Some(true) => {
                self.genres.insert(g, false);
            }
            Some(false) => {}
        }
    }
    fn matches(&self, item: &SeasonItem, model: &Model) -> bool {
        let a = &item.anime;
        let entries = &model.state().entries;
        let entry = entries.get(&a.id).filter(|e| is_in_list(Some(e)));
        self.kind.is_none_or(|k| k == a.kind)
            && self.status.is_none_or(|s| s == a.status)
            && self
                .genres
                .iter()
                .all(|(g, include)| a.genres.contains(g) == *include)
            && match self.membership {
                Membership::All => true,
                Membership::Absent => entry.is_none(),
                Membership::Maybe => is_maybe(item, model),
                Membership::Planned => entry.is_some_and(|e| e.status == ListStatus::PlanToWatch),
            }
            && match self.series {
                Series::All => true,
                Series::New => !item.sequel,
                Series::Sequel => item.sequel,
                Series::Followed => item.prequels.iter().any(|id| {
                    entries
                        .get(id)
                        .is_some_and(|e| is_in_list(Some(e)) && e.status == ListStatus::Completed)
                }),
            }
    }
}
fn is_maybe(item: &SeasonItem, model: &Model) -> bool {
    model.session.season_maybe.contains(&item.anilist_id.0)
        && !is_in_list(model.state().entries.get(&item.anime.id))
}
pub struct Seasons {
    model: Entity<Model>,
    season: Season,
    items: Vec<SeasonItem>,
    layout: Layout,
    sort: Sort,
    desc: bool,
    filters: Filters,
    expanded: bool,
    limit: usize,
    loading: bool,
    error: Option<String>,
    generation: u64,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<()> for Seasons {}
fn next_season(date: jiff::civil::Date) -> Season {
    // AniList uses calendar quarters. Shiori's date-based labels include
    // December in winter, which would skip January when browsing in December.
    let name = [
        SeasonName::Winter,
        SeasonName::Spring,
        SeasonName::Summer,
        SeasonName::Fall,
    ][(date.month() as usize - 1) / 3];
    Season::new(name, date.year() as u16).next()
}

impl Seasons {
    pub fn new(model: Entity<Model>, cx: &mut Context<Self>) -> Self {
        let season = next_season(format::today_in_japan());
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe(&model, |this, _, event: &AppEvent, cx| {
                if matches!(event, AppEvent::ListReplaced) {
                    this.items.clear();
                    this.generation += 1;
                    this.loading = false;
                    cx.notify();
                }
            }),
        ];
        Self {
            model,
            season,
            items: vec![],
            layout: Layout::Details,
            sort: Sort::Popularity,
            desc: true,
            filters: Filters::default(),
            expanded: false,
            limit: PAGE,
            loading: false,
            error: None,
            generation: 0,
            _subscriptions: subscriptions,
        }
    }
    pub fn details(&self) -> bool {
        self.layout == Layout::Details
    }
    pub fn show(&mut self, cx: &mut Context<Self>) {
        if self.items.is_empty() && !self.loading {
            self.load(self.season, cx);
        }
    }
    fn load(&mut self, season: Season, cx: &mut Context<Self>) {
        self.season = season;
        self.items.clear();
        self.error = None;
        self.loading = true;
        self.limit = PAGE;
        self.generation += 1;
        let generation = self.generation;
        let page = cx.weak_entity();
        self.model.update(cx, |model, cx| {
            let api = model.anilist().clone();
            let service = model.state().catalog_service();
            model.request(
                async move { api.season(season, service).await },
                cx,
                move |model, result, cx| {
                    let Some(page) = page.upgrade() else { return };
                    if page.read(cx).generation != generation
                        || model.state().catalog_service() != service
                    {
                        return;
                    }
                    let result = result.map_err(|e| e.to_string()).and_then(|items| {
                        let anime = items
                            .iter()
                            .map(|item| {
                                let a = &item.anime;
                                // Keep MAL's metadata for existing entries. Only AniList supplies airing times.
                                if service == ServiceId::MyAnimeList
                                    && let Some(existing) = model.state().anime.get(&a.id)
                                {
                                    let mut copy = existing.clone();
                                    copy.next_episode_time = a.next_episode_time;
                                    copy.last_aired_episode = a.last_aired_episode;
                                    return copy;
                                }
                                a.clone()
                            })
                            .collect();
                        let events = model
                            .startup
                            .state
                            .store_anime(anime)
                            .map_err(|e| e.to_string())?;
                        model.emit(events, cx);
                        Ok(items)
                    });
                    page.update(cx, |this, cx| {
                        this.loading = false;
                        match result {
                            Ok(items) => this.items = items,
                            Err(e) => this.error = Some(e),
                        }
                        cx.notify();
                    });
                },
            );
        });
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.limit = PAGE;
        cx.notify()
    }
    fn menu<T: Copy + PartialEq + 'static>(
        id: &'static str,
        label: String,
        value: T,
        choices: Vec<(T, String)>,
        set: fn(&mut Self, T),
        cx: &Context<Self>,
    ) -> impl IntoElement + use<T> {
        let page = cx.weak_entity();
        Button::new(id)
            .small()
            .ghost()
            .label(format!("{label} ▾"))
            .dropdown_menu(move |mut menu, _, _| {
                for (key, name) in &choices {
                    let key = *key;
                    let page = page.clone();
                    menu = menu.item(
                        PopupMenuItem::new(name.clone())
                            .checked(value == key)
                            .on_click(move |_, _, cx| {
                                let _ = page.update(cx, |this, cx| {
                                    set(this, key);
                                    this.refresh(cx)
                                });
                            }),
                    );
                }
                menu
            })
    }
    fn controls(&self, cx: &Context<Self>) -> AnyElement {
        let f = &self.filters;
        let sorts = [
            Sort::Popularity,
            Sort::Trending,
            Sort::Score,
            Sort::Premiere,
            Sort::Next,
            Sort::Title,
            Sort::Favorites,
        ]
        .into_iter()
        .map(|s| (s, s.label()))
        .collect();
        let mut controls = v_flex().flex_none().gap_1().child(
            h_flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("expand")
                        .small()
                        .label(t!("season-filters"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.expanded = !this.expanded;
                            cx.notify()
                        })),
                )
                .child(Self::menu(
                    "chart-sort",
                    t!("sort-by", column = self.sort.label()),
                    self.sort,
                    sorts,
                    |this, s| {
                        this.sort = s;
                        this.desc = s.descending()
                    },
                    cx,
                ))
                .child(
                    Button::new("direction")
                        .small()
                        .label(if self.desc { "↓" } else { "↑" })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.desc = !this.desc;
                            this.refresh(cx)
                        })),
                ),
        );
        let kinds = std::iter::once((None, t!("search-any-type")))
            .chain(
                [
                    AnimeType::Tv,
                    AnimeType::Movie,
                    AnimeType::Ova,
                    AnimeType::Ona,
                    AnimeType::Special,
                    AnimeType::Music,
                ]
                .into_iter()
                .map(|k| (Some(k), format::type_label(k))),
            )
            .collect::<Vec<_>>();
        let statuses = vec![
            (None, t!("search-any-status")),
            (Some(AiringStatus::NotYetAired), t!("airing-not-yet")),
            (Some(AiringStatus::Airing), t!("airing-current")),
            (Some(AiringStatus::FinishedAiring), t!("airing-finished")),
        ];
        let membership = vec![
            (Membership::All, t!("season-any-list")),
            (Membership::Absent, t!("status-not-in-list")),
            (Membership::Maybe, t!("season-maybe")),
            (Membership::Planned, t!("status-plan-to-watch")),
        ];
        let series = vec![
            (Series::All, t!("season-any-series")),
            (Series::New, t!("season-new")),
            (Series::Sequel, t!("season-sequels")),
            (Series::Followed, t!("season-followed")),
        ];
        let mut chips = h_flex().flex_wrap().gap_1();
        let mut menus = h_flex().flex_wrap().gap_1();
        macro_rules! field {
            ($field:ident,$options:ident,$default:expr) => {
                let label = $options
                    .iter()
                    .find(|(k, _)| *k == f.$field)
                    .unwrap()
                    .1
                    .clone();
                if f.$field != $default {
                    chips = chips.child(
                        Button::new(concat!("clear-", stringify!($field)))
                            .xsmall()
                            .label(format!("{label} ×"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filters.$field = $default;
                                this.refresh(cx)
                            })),
                    );
                }
                menus = menus.child(Self::menu(
                    stringify!($field),
                    label,
                    f.$field,
                    $options,
                    |this, v| this.filters.$field = v,
                    cx,
                ));
            };
        }
        field!(kind, kinds, None);
        field!(status, statuses, None);
        field!(membership, membership, Membership::All);
        field!(series, series, Series::All);
        if self.expanded {
            let mut genres = h_flex().flex_wrap().gap_1();
            for (ix, g) in self
                .items
                .iter()
                .flat_map(|i| &i.anime.genres)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .enumerate()
            {
                let key = g.clone();
                let prefix = match f.genres.get(g) {
                    Some(true) => "+ ",
                    Some(false) => "− ",
                    None => "",
                };
                genres = genres.child(
                    Button::new(("genre", ix))
                        .xsmall()
                        .label(format!("{prefix}{g}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.filters.cycle(key.clone());
                            this.refresh(cx)
                        })),
                );
            }
            controls = controls.child(
                v_flex()
                    .gap_1()
                    .p_2()
                    .rounded_md()
                    .bg(cx.theme().muted)
                    .child(menus)
                    .child(div().text_xs().child(t!("season-genres")))
                    .child(genres),
            );
        }
        for (ix, (g, on)) in f.genres.iter().enumerate() {
            let key = g.clone();
            let prefix = if *on { "" } else { "− " };
            chips = chips.child(
                Button::new(("drop-genre", ix))
                    .xsmall()
                    .label(format!("{prefix}{g} ×"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filters.genres.remove(&key);
                        this.refresh(cx)
                    })),
            );
        }
        if f.kind.is_some()
            || f.status.is_some()
            || f.membership != Membership::All
            || f.series != Series::All
            || !f.genres.is_empty()
        {
            controls = controls.child(
                chips.child(
                    Button::new("clear")
                        .xsmall()
                        .ghost()
                        .label(t!("menu-clear"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.filters = Filters::default();
                            this.refresh(cx)
                        })),
                ),
            );
        }
        controls.into_any_element()
    }
    fn card(&self, item: &SeasonItem, cx: &mut Context<Self>) -> AnyElement {
        let a = &item.anime;
        let id = a.id;
        let key = item.anilist_id.0;
        let ix = key as usize;
        let model = self.model.read(cx);
        let title = model.state().title(id);
        let entry = model
            .state()
            .entries
            .get(&id)
            .filter(|e| is_in_list(Some(e)))
            .map(|e| e.status);
        let maybe = is_maybe(item, model);
        let selected = model.selected == Some(id) && self.details();
        let mut meta = a.studios.clone();
        meta.push(format::type_label(a.kind));
        if !matches!(self.sort, Sort::Title | Sort::Next | Sort::Premiere)
            && let Some(value) = self.sort.value(item)
        {
            let metric = if self.sort == Sort::Score {
                format!("{value}%")
            } else {
                value.to_string()
            };
            meta.push(format!("{} {metric}", self.sort.label()));
        }
        let date = if let Some(time) = a.next_episode_time.filter(|_| self.sort != Sort::Premiere) {
            let local = time.to_zoned_datetime(jiff::tz::TimeZone::system());
            format!(
                "{} {:02}:{:02} · #{}",
                format::day_month(local.date()),
                local.hour(),
                local.minute(),
                a.last_aired_episode + 1
            )
        } else if !a.date_started.is_set() {
            t!("season-unknown")
        } else {
            let d = a.date_started;
            match (d.month, d.day) {
                (0, _) => d.year.to_string(),
                (m, 0) => format!("{} {}", format::month_short(m as i8), d.year),
                _ => format::date_label(d),
            }
        };
        let muted = cx.theme().muted_foreground;
        let accent = style::accent(cx);
        let mut buttons = h_flex().gap_1().flex_wrap();
        if let Some(status) = entry {
            buttons = buttons.child(
                div()
                    .text_xs()
                    .text_color(accent)
                    .child(format!("✓ {}", format::status_label(status))),
            );
        } else {
            buttons = buttons
                .child(
                    Button::new(("maybe", ix))
                        .xsmall()
                        .ghost()
                        .label(format!(
                            "{} {}",
                            if maybe { "★" } else { "☆" },
                            t!("season-maybe")
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |model, cx| {
                                let ids = &mut model.session.season_maybe;
                                if ids.contains(&key) {
                                    ids.retain(|v| *v != key)
                                } else {
                                    ids.push(key)
                                }
                                model.session_changed(cx);
                                cx.notify();
                            });
                        })),
                )
                .child(
                    Button::new(("plan", ix))
                        .xsmall()
                        .label(format!("+ {}", t!("status-plan-to-watch")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |model, cx| {
                                if is_in_list(model.state().entries.get(&id)) {
                                    return;
                                }
                                let mut entry = ListEntry::new(id);
                                entry.status = ListStatus::PlanToWatch;
                                model.save_entry(entry, cx);
                                if is_in_list(model.state().entries.get(&id)) {
                                    model.session.season_maybe.retain(|v| *v != key);
                                    model.session_changed(cx);
                                }
                            });
                        })),
                );
        }
        let image = poster::view(&self.model, id, cx);
        v_flex()
            .w(px(380.))
            .max_w_full()
            .flex_grow(1.)
            .rounded_md()
            .border_1()
            .border_color(if selected { accent } else { cx.theme().border })
            .overflow_hidden()
            .child(
                h_flex()
                    .id(("chart", ix))
                    .cursor_pointer()
                    .gap_2()
                    .p_2()
                    .hover(|s| s.bg(cx.theme().table_hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.layout = Layout::Details;
                        cx.emit(());
                        inspector::open(&this.model, id, window, cx)
                    }))
                    .child(div().w(px(100.)).h(px(144.)).flex_none().child(image))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(div().text_sm().font_semibold().line_clamp(2).child(title))
                            .child(
                                div()
                                    .text_xs()
                                    .truncate()
                                    .text_color(muted)
                                    .child(meta.join(" · ")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .truncate()
                                    .text_color(accent)
                                    .child(a.genres.join(" · ")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .line_clamp(4)
                                    .child(format::opening(&format::plain_text(&a.synopsis), 250)),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .bg(cx.theme().muted)
                    .px_2()
                    .py_1()
                    .gap_1()
                    .flex_wrap()
                    .justify_between()
                    .child(div().text_xs().child(date))
                    .child(buttons),
            )
            .into_any_element()
    }
}
impl Render for Seasons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut header = h_flex()
            .flex_wrap()
            .gap_1()
            .child(div().text_lg().font_semibold().child(t!("seasons")));
        for (id, label, season) in [
            ("prev", "‹".to_string(), self.season.previous()),
            ("reload", format::season_name(self.season), self.season),
            ("next", "›".to_string(), self.season.next()),
        ] {
            header = header.child(
                Button::new(id)
                    .small()
                    .ghost()
                    .label(label)
                    .tooltip(match id {
                        "prev" => t!("search-previous-season"),
                        "next" => t!("search-next-season"),
                        _ => t!("menu-refresh"),
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.load(season, cx))),
            );
        }
        for (id, label, layout) in [
            ("details", t!("menu-details"), Layout::Details),
            ("wide", t!("season-wide"), Layout::Wide),
            ("shortlist", t!("season-shortlist"), Layout::Shortlist),
        ] {
            header = header.child(
                Button::new(id)
                    .small()
                    .when(self.layout != layout, |b| b.ghost())
                    .label(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.layout = layout;
                        cx.emit(());
                        cx.notify()
                    })),
            );
        }
        let model = self.model.read(cx);
        let mut rows: Vec<_> = self
            .items
            .iter()
            .filter(|i| self.filters.matches(i, model))
            .collect();
        rows.sort_by_cached_key(|i| model.state().title(i.anime.id).to_lowercase());
        if self.sort == Sort::Title {
            if self.desc {
                rows.reverse()
            }
        } else {
            rows.sort_by(|a, b| compare(self.sort.value(a), self.sort.value(b), self.desc))
        }
        let total = rows.len();
        let mut body = v_flex()
            .id("season-results")
            .size_full()
            .overflow_y_scroll()
            .p_3()
            .gap_2()
            .child(header.flex_none())
            .child(self.controls(cx));
        if self.loading {
            return body.child(t!("status-searching"));
        }
        if let Some(error) = &self.error {
            return body.child(error.clone()).child(
                Button::new("retry")
                    .label(t!("menu-refresh"))
                    .on_click(cx.listener(|this, _, _, cx| this.load(this.season, cx))),
            );
        }
        if total == 0 {
            return body.child(t!("link-no-matches"));
        }
        let groups = if self.layout == Layout::Shortlist {
            let (maybe, other): (Vec<_>, Vec<_>) =
                rows.into_iter().partition(|i| is_maybe(i, model));
            let (listed, rest): (Vec<_>, Vec<_>) = other
                .into_iter()
                .partition(|i| is_in_list(model.state().entries.get(&i.anime.id)));
            vec![
                (t!("season-maybe"), maybe),
                (t!("season-library"), listed),
                (t!("season-browse"), rest),
            ]
        } else {
            vec![(format!("{total} / {}", self.items.len()), rows)]
        };
        let mut more = false;
        for (label, items) in groups {
            if items.is_empty() {
                continue;
            }
            more |= items.len() > self.limit;
            let mut grid = h_flex().flex_none().items_start().flex_wrap().gap_2();
            for item in items.into_iter().take(self.limit) {
                grid = grid.child(self.card(item, cx));
            }
            body = body
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(label),
                )
                .child(grid);
        }
        body.when(more, |b| {
            b.child(
                Button::new("more")
                    .label(t!("search-load-more"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.limit += PAGE;
                        cx.notify()
                    })),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn december_opens_january() {
        assert_eq!(
            next_season(jiff::civil::date(2026, 12, 30)),
            Season::new(SeasonName::Winter, 2027)
        );
    }
    #[test]
    fn unknown_last_in_both_orders() {
        for desc in [true, false] {
            let mut v = [None, Some(3), Some(1)];
            v.sort_by(|a, b| compare(*a, *b, desc));
            assert_eq!(v[2], None);
            assert_eq!(v[0], Some(if desc { 3 } else { 1 }));
        }
    }
    #[test]
    fn genre_cycles_through_include_exclude_clear() {
        let mut f = Filters::default();
        for expected in [Some(true), Some(false), None] {
            f.cycle("Drama".into());
            assert_eq!(f.genres.get("Drama").copied(), expected)
        }
    }
}
