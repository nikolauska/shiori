//! Where the list lives: on this computer only, or in an account on the
//! list service. The first-start question and moving the list later.

use shiori_app::t;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Context, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{
    ActiveTheme as _, Icon, IconName, StyledExt as _, WindowExt as _, h_flex, v_flex,
};
use std::path::PathBuf;

use jiff::Timestamp;
use shiori_app::refresh::anime_to_refresh;
use shiori_app::state::AppEvent;
use shiori_app::{backup, upload};
use shiori_core::entry::is_in_list;
use shiori_core::{AnimeId, ServiceId};
use shiori_store::ListLocation;
use shiori_sync::anilist::AniList;

use super::format;
use super::icons::AppIcon;
use super::model::Model;
use super::pages;

impl Model {
    /// There is an account to synchronize with, signed in or not.
    pub fn has_account(&self) -> bool {
        let account = self.account();
        !account.username.is_empty() || account.token.is_some()
    }

    /// Makes `service`'s account list the current one, from this computer's
    /// list or from another service's account.
    pub fn use_account(&mut self, service: ServiceId, cx: &mut Context<Self>) -> bool {
        if self.syncing {
            self.set_error(t!("status-wait-sync"), cx);
            return false;
        }
        if let Err(error) = self.startup.use_account(service) {
            tracing::error!("Could not open the list: {error:#}");
            self.set_error(t!("error-open-list", error = format!("{error:#}")), cx);
            return false;
        }
        if let Err(error) = self.rebuild_clients() {
            self.set_error(
                t!(
                    "error-reach",
                    service = service.name(),
                    error = format!("{error:#}")
                ),
                cx,
            );
        }
        self.list_replaced(cx);
        self.set_status(t!("location-using", service = service.name()), cx);
        if self.state().settings.sync_enabled && self.account().token.is_some() {
            self.synchronize(cx);
        }
        true
    }

    /// Removes the active service's tokens. The username and the list stay;
    /// a public list can still be read.
    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        if self.syncing {
            self.set_error(t!("status-wait-sync"), cx);
            return;
        }
        if let Err(error) = self.startup.forget_tokens() {
            self.set_error(t!("error-remove-token", error = format!("{error:#}")), cx);
            return;
        }
        if let Some(service) = self.service().as_myanimelist() {
            service.forget_tokens();
        }
        self.startup.state.signed_in = false;
        let name = self.service_name();
        self.emit(vec![AppEvent::AuthenticationChanged(false)], cx);
        self.set_status(t!("location-signed-out", service = name), cx);
    }

    /// Opens the list kept at `to` in place of the current one.
    pub fn move_list(&mut self, to: ListLocation, copy: bool, cx: &mut Context<Self>) {
        // A queue answer arriving after the move would land in the other
        // list's queue.
        if self.syncing {
            self.set_error(t!("status-wait-sync"), cx);
            return;
        }
        if let Err(error) = self.startup.move_list(to, copy) {
            tracing::error!("Could not open the list: {error:#}");
            self.set_error(t!("error-open-list", error = format!("{error:#}")), cx);
            return;
        }
        self.list_replaced(cx);
        let service = self.service_name();
        match to {
            ListLocation::Local => {
                self.set_status(t!("location-now-local"), cx);
                self.local_upkeep(cx);
            }
            ListLocation::Account => {
                self.set_status(t!("location-using", service = service), cx);
                if self.state().settings.sync_enabled {
                    self.synchronize(cx);
                }
            }
        }
    }
}

impl Model {
    /// Everything that was about anime in the list just closed or replaced.
    fn list_replaced(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.selection.clear();
        self.tracker.suggestion = None;
        if let Some(media) = self.tracker.media.clone() {
            self.media_found(Some(media), cx);
        }
        self.recognize_library_again(cx);
        self.emit(vec![AppEvent::ListReplaced, AppEvent::SettingsChanged], cx);
    }

    /// What a local list needs now and then, in place of synchronizing:
    /// fresh anime data, and a weekly backup.
    pub fn local_upkeep(&mut self, cx: &mut Context<Self>) {
        if !self.state().is_local() {
            return;
        }
        self.refresh_anime_data(false, cx);
        if !self.state().settings.backup_weekly {
            return;
        }
        let dir = self.startup.folders.backups();
        let today = jiff::ZonedDateTime::now().date();
        match backup::back_up_weekly(self.state(), &dir, today) {
            Ok(Some(path)) => {
                tracing::info!("Backed up the list to {}", path.display());
                self.last_backup = Some(today);
                cx.notify();
            }
            Ok(None) => {}
            // Unlike a failed refresh this matters: the backup is the only
            // other copy of the list.
            Err(error) => {
                tracing::error!("Could not back up the list: {error:#}");
                self.set_error(t!("error-backup", error = format!("{error:#}")), cx);
            }
        }
    }

    /// Uploads the list kept on this computer to the account. The merge
    /// waits for the account's list to be fetched, so it is made against
    /// what the account has now.
    pub fn upload_local_list(&mut self, cx: &mut Context<Self>) {
        if self.state().is_local() || !self.startup.has_local_list() {
            return;
        }
        self.pending_upload = true;
        self.set_status(t!("location-uploading"), cx);
        // A sync already running picks the upload up at its fetch.
        if !self.syncing {
            self.synchronize(cx);
        }
    }

    /// Merges the local list into the freshly fetched account list. True
    /// when something was queued to send.
    pub(super) fn upload_now(&mut self, cx: &mut Context<Self>) -> bool {
        let loaded = match self.startup.load_local_list() {
            Ok(loaded) => loaded,
            Err(error) => {
                tracing::error!("Could not read the local list: {error:#}");
                self.set_error(t!("error-read-local", error = format!("{error:#}")), cx);
                return false;
            }
        };
        // A MyAnimeList account uses other ids than the local list.
        let (anime, entries, skipped) = if self.state().service == ServiceId::MyAnimeList {
            upload::to_mal_ids(&loaded.anime, loaded.entries.into_values())
        } else {
            (
                loaded.anime,
                loaded.entries.into_values().collect(),
                Vec::new(),
            )
        };
        if !skipped.is_empty() {
            tracing::info!("Not uploaded, no MyAnimeList id: {}", skipped.join(", "));
        }
        let result = upload::merge(&mut self.startup.state, &anime, entries, Timestamp::now());
        match result {
            Ok((merged, events)) => {
                self.emit(events, cx);
                let service = self.service_name();
                let mut text = t!(
                    "location-uploaded",
                    service = &service,
                    added = merged.added,
                    updated = merged.updated
                );
                match skipped.len() {
                    0 => {}
                    1 => {
                        text.push(' ');
                        text.push_str(&t!(
                            "location-not-on-one",
                            service = &service,
                            title = &skipped[0]
                        ));
                    }
                    n => {
                        text.push(' ');
                        text.push_str(&t!("location-not-on-many", service = &service, count = n));
                    }
                }
                self.set_status(text, cx);
                merged.added + merged.updated > 0
            }
            Err(error) => {
                self.apply(Err(error), cx);
                false
            }
        }
    }

    /// Saves a backup where the user chose.
    pub fn back_up_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match self.startup.state.back_up(&path) {
            Ok(()) => self.saved(&t!("location-backed-up"), &path, None, cx),
            Err(error) => {
                tracing::error!("Could not back up to {}: {error:#}", path.display());
                self.set_error(t!("error-backup", error = format!("{error:#}")), cx);
            }
        }
    }

    /// Tells the main window a file was written, by its name only; the
    /// notification opens its folder.
    pub(super) fn saved(
        &mut self,
        title: &str,
        path: &std::path::Path,
        detail: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let folder = path.parent().map(PathBuf::from).unwrap_or_default();
        let detail = detail.unwrap_or_else(|| file_name(path));
        self.set_status(
            t!("location-saved", what = title, file = file_name(path)),
            cx,
        );
        cx.emit(super::model::UiRequest::Saved {
            title: title.to_owned().into(),
            detail: detail.into(),
            folder,
        });
    }

    /// Replaces the local list with a backup. The list as it was is saved
    /// first, so restoring the wrong file can be undone.
    pub fn restore(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !self.state().is_local() {
            return;
        }
        let saved = backup::before_restore(&self.startup.folders.backups());
        if let Err(error) = self.state().back_up(&saved) {
            tracing::error!("Could not save the list before restoring: {error:#}");
            self.set_error(t!("error-save-first", error = format!("{error:#}")), cx);
            return;
        }
        match self.startup.state.restore(&path) {
            Ok(()) => {
                self.list_replaced(cx);
                self.set_status(t!("location-restored", file = file_name(&path)), cx);
            }
            Err(error) => {
                tracing::error!("Could not restore {}: {error:#}", path.display());
                self.set_error(t!("error-restore", error = format!("{error:#}")), cx);
            }
        }
    }

    /// Fetches the list's followed anime again, 50 to a request. `asked`
    /// is the user's "Refresh anime data": every followed anime is fetched
    /// and the outcome is shown. Otherwise only stale ones are, quietly,
    /// since a missing connection is no news to the user.
    pub fn refresh_anime_data(&mut self, asked: bool, cx: &mut Context<Self>) {
        if self.refreshing {
            return;
        }
        let ids = anime_to_refresh(
            self.state(),
            Timestamp::now(),
            format::today_in_japan(),
            asked,
        );
        if ids.is_empty() {
            if asked {
                self.set_status(t!("location-data-current"), cx);
            }
            return;
        }
        if asked {
            self.set_status(t!("location-refreshing", count = ids.len()), cx);
        }
        self.refreshing = true;
        self.refresh_batch(ids, 0, asked, cx);
    }

    /// One request at a time, so a large list stays within AniList's rate
    /// limit.
    fn refresh_batch(
        &mut self,
        mut ids: Vec<AnimeId>,
        done: usize,
        asked: bool,
        cx: &mut Context<Self>,
    ) {
        let rest = ids.split_off(ids.len().min(AniList::IDS_PER_REQUEST));
        let service = self.anilist().clone();
        self.request(
            async move { service.fetch_anime_by_ids(&ids).await },
            cx,
            move |this, result, cx| match result {
                Ok(anime) => {
                    let done = done + anime.len();
                    let result = this.startup.state.store_anime(anime);
                    this.apply(result, cx);
                    if rest.is_empty() {
                        this.refreshing = false;
                        if asked {
                            this.set_status(t!("location-refreshed", count = done), cx);
                        }
                    } else {
                        this.refresh_batch(rest, done, asked, cx);
                    }
                }
                Err(error) => {
                    this.refreshing = false;
                    tracing::warn!("Could not refresh anime data: {error}");
                    if asked {
                        this.set_error(t!("error-refresh", error = error.to_string()), cx);
                    }
                }
            },
        );
    }
}

impl Model {
    /// For a MyAnimeList list: copies next-episode times from AniList, 50
    /// anime to a request, one request at a time. Quiet on failure; the
    /// schedule is then only as fresh as the last time this worked.
    pub(super) fn borrow_airing_times(&mut self, cx: &mut Context<Self>) {
        if self.state().catalog_service() != ServiceId::MyAnimeList {
            return;
        }
        let ids = shiori_app::airing::ids_to_look_up(self.state());
        self.airing_batch(ids, cx);
    }

    fn airing_batch(&mut self, mut ids: Vec<u32>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        let rest = ids.split_off(ids.len().min(AniList::IDS_PER_REQUEST));
        let service = self.anilist().clone();
        self.request(
            async move { service.fetch_anime_by_mal_ids(&ids).await },
            cx,
            move |this, result, cx| match result {
                Ok(found) => {
                    let updated =
                        shiori_app::airing::with_airing_times(&this.state().anime, &found);
                    if !updated.is_empty() {
                        let result = this.startup.state.store_anime(updated);
                        this.apply(result, cx);
                    }
                    this.airing_batch(rest, cx);
                }
                Err(error) => tracing::warn!("Could not get airing times from AniList: {error}"),
            },
        );
    }
}

/// A path as its file name, which is what people recognize.
pub fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// When the newest automatic backup was made, for Settings and the sidebar.
pub fn backed_up(last: Option<jiff::civil::Date>) -> String {
    let Some(last) = last else {
        return t!("backup-never");
    };
    let today = jiff::ZonedDateTime::now().date();
    if last == today {
        t!("backup-today")
    } else if last.tomorrow().ok() == Some(today) {
        t!("backup-yesterday")
    } else {
        t!(
            "backup-on",
            date = super::format::day_month(last),
            year = last.year().to_string()
        )
    }
}

/// Nothing is chosen yet and there is no account that would answer for the
/// user, so the first start asks.
pub fn should_ask(model: &Model) -> bool {
    model.state().settings.list.is_none() && !model.has_account()
}

type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// A number worth seeing before choosing, such as how many anime a list has.
struct Stat {
    icon: AppIcon,
    value: String,
    label: String,
}

/// One answer: an icon, a few words, and what choosing it does.
struct Card {
    icon: AppIcon,
    title: String,
    hint: String,
    /// The suggested answer, drawn out.
    primary: bool,
    run: Run,
}

fn card(
    icon: AppIcon,
    title: impl Into<String>,
    hint: impl Into<String>,
    primary: bool,
    run: Run,
) -> Card {
    Card {
        icon,
        title: title.into(),
        hint: hint.into(),
        primary,
        run,
    }
}

fn stat(icon: AppIcon, value: impl Into<String>, label: impl Into<String>) -> Stat {
    Stat {
        icon,
        value: value.into(),
        label: label.into(),
    }
}

/// A question answered by clicking a card. Stats show what is at stake;
/// two of them are joined by an arrow, as "from → to".
fn ask(title: String, stats: Vec<Stat>, cards: Vec<Card>, window: &mut Window, cx: &mut App) {
    let stats = Rc::new(stats);
    let cards = Rc::new(cards);
    window.open_dialog(cx, move |dialog, _, cx| {
        let theme = cx.theme();
        let (border, muted, muted_fg, primary) = (
            theme.border,
            theme.muted,
            theme.muted_foreground,
            theme.primary,
        );
        let tiles = stats.iter().enumerate().flat_map(|(ix, s)| {
            let tile = v_flex()
                .flex_1()
                .items_center()
                .gap_1()
                .p_3()
                .rounded_lg()
                .bg(muted)
                .child(Icon::new(s.icon).size_5().text_color(muted_fg))
                .child(div().text_2xl().font_bold().child(s.value.clone()))
                .child(div().text_xs().text_color(muted_fg).child(s.label.clone()))
                .into_any_element();
            let arrow = (ix > 0).then(|| {
                Icon::new(AppIcon::ArrowRight)
                    .size_5()
                    .text_color(muted_fg)
                    .into_any_element()
            });
            arrow.into_iter().chain([tile])
        });
        let choices = cards.iter().enumerate().map(|(ix, c)| {
            let run = c.run.clone();
            h_flex()
                .id(("card", ix))
                .gap_3()
                .p_3()
                .rounded_lg()
                .border_1()
                .border_color(if c.primary { primary } else { border })
                .cursor_pointer()
                .hover(|card| card.bg(muted))
                .child(
                    div()
                        .size_10()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .map(|tile| {
                            if c.primary {
                                tile.bg(primary).text_color(theme.primary_foreground)
                            } else {
                                tile.bg(muted).text_color(muted_fg)
                            }
                        })
                        .child(Icon::new(c.icon).size_5()),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_semibold().child(c.title.clone()))
                        .child(div().text_sm().text_color(muted_fg).child(c.hint.clone())),
                )
                .child(
                    Icon::new(IconName::ChevronRight)
                        .size_4()
                        .text_color(muted_fg),
                )
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    run(window, cx);
                })
        });
        dialog
            .title(title.clone())
            .width(px(440.))
            .child(
                v_flex()
                    .gap_4()
                    .when(!stats.is_empty(), |body| {
                        body.child(h_flex().gap_3().items_center().children(tiles))
                    })
                    .child(v_flex().gap_2().children(choices)),
            )
            .footer(
                h_flex().justify_end().child(
                    Button::new("cancel")
                        .ghost()
                        .label(t!("menu-cancel"))
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ),
            )
    });
}

/// The first-start question.
pub fn ask_first(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let account: Run = {
        let model = model.clone();
        Rc::new(move |window, cx| {
            model.update(cx, |model, cx| {
                model.use_account(ServiceId::AniList, cx);
            });
            pages::settings::open(&model, window, cx);
        })
    };
    // Straight to signing in (decision I39); cancelling it leaves the user
    // in Settings with MyAnimeList chosen.
    let myanimelist: Run = {
        let model = model.clone();
        Rc::new(move |window, cx| {
            let switched = model.update(cx, |model, cx| {
                model.use_account(ServiceId::MyAnimeList, cx)
            });
            if switched {
                pages::settings::open(&model, window, cx);
                super::mal_sign_in::open(&model, window, cx);
            }
        })
    };
    let local: Run = {
        let model = model.clone();
        Rc::new(move |window, cx| to_local(&model, window, cx))
    };
    ask(
        t!("location-ask-where"),
        Vec::new(),
        vec![
            card(
                AppIcon::Laptop,
                t!("main-on-this-computer"),
                t!("location-no-account"),
                true,
                local,
            ),
            card(
                AppIcon::Cloud,
                t!("location-in-anilist"),
                t!("location-synced-anilist"),
                false,
                account,
            ),
            card(
                AppIcon::Cloud,
                t!("location-in-mal"),
                t!("location-synced-mal"),
                false,
                myanimelist,
            ),
        ],
        window,
        cx,
    );
}

fn list_count(model: &Model) -> usize {
    model
        .state()
        .entries
        .values()
        .filter(|e| is_in_list(Some(e)))
        .count()
}

/// Moves to this computer, asking first whether a new local list starts
/// with a copy of the current one.
fn to_local(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let (has_local, count, service) = {
        let model = model.read(cx);
        (
            model.startup.has_local_list(),
            list_count(model),
            model.service_name(),
        )
    };
    let start = move |copy: bool, model: &Entity<Model>| -> Run {
        let model = model.clone();
        Rc::new(move |_, cx| {
            model.update(cx, |model, cx| {
                model.move_list(ListLocation::Local, copy, cx)
            })
        })
    };
    if has_local || count == 0 {
        start(false, model)(window, cx);
        return;
    }
    ask(
        t!("location-start-local"),
        vec![stat(
            AppIcon::Cloud,
            count.to_string(),
            t!("location-on-service", service = &service),
        )],
        vec![
            card(
                AppIcon::Copy,
                t!("location-copy"),
                t!("location-copy-hint", service = &service),
                true,
                start(true, model),
            ),
            card(
                AppIcon::FilePlus,
                t!("location-start-empty"),
                t!("location-start-empty-hint"),
                false,
                start(false, model),
            ),
        ],
        window,
        cx,
    );
}

/// Where Settings can put the list: this computer, or one service's account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Local,
    Account(ServiceId),
}

/// Where the list is now, as Settings shows it. Before the user has chosen,
/// an existing account means the list is already the account's.
pub fn current_place(model: &Model) -> Place {
    let state = model.state();
    match state.settings.list {
        Some(ListLocation::Local) => Place::Local,
        Some(ListLocation::Account) => Place::Account(state.service),
        None if model.has_account() => Place::Account(state.service),
        None => Place::Local,
    }
}

/// Moves the list from Settings, after asking.
pub fn change(model: &Entity<Model>, to: Place, window: &mut Window, cx: &mut App) {
    let (current, chosen, has_local, active, count) = {
        let model = model.read(cx);
        (
            current_place(model),
            model.state().settings.list,
            model.startup.has_local_list(),
            model.state().service,
            list_count(model),
        )
    };
    if current == to {
        return;
    }
    let model = model.clone();
    let service = match to {
        Place::Local if !has_local => return to_local(&model, window, cx),
        Place::Local => {
            let name = active.name();
            return ask(
                t!("location-ask-local"),
                Vec::new(),
                vec![card(
                    AppIcon::Laptop,
                    t!("location-use-local"),
                    t!("location-stays", service = &name),
                    true,
                    Rc::new(move |window, cx| to_local(&model, window, cx)),
                )],
                window,
                cx,
            );
        }
        Place::Account(service) => service,
    };
    // Nothing was chosen yet, so the list already is the account's;
    // choosing only records it.
    if chosen.is_none() && service == active {
        model.update(cx, |model, cx| {
            model.move_list(ListLocation::Account, false, cx)
        });
        return;
    }
    let name = service.name();
    let signed_in = model.read(cx).startup.has_token(service);
    // Switches, then signs in or uploads as asked. Signing in to
    // MyAnimeList is its own dialog; AniList's token field is in Settings.
    let use_account = |upload: bool| -> Run {
        let model = model.clone();
        Rc::new(move |window, cx| {
            let switched = model.update(cx, |model, cx| {
                let switched = model.use_account(service, cx);
                if switched && upload {
                    model.upload_local_list(cx);
                }
                switched
            });
            if switched && !signed_in && service == ServiceId::MyAnimeList {
                super::mal_sign_in::open(&model, window, cx);
            }
        })
    };
    if let Place::Account(from) = current {
        // From one account to another: nothing is copied, each service has
        // its own list (decision I40).
        let from_count = count;
        return ask(
            if signed_in {
                t!("location-ask-other-account")
            } else {
                t!("location-ask-switch")
            },
            vec![
                stat(
                    AppIcon::Cloud,
                    from.name(),
                    t!("anime-count", count = from_count),
                ),
                stat(
                    AppIcon::Cloud,
                    name,
                    if signed_in {
                        t!("location-signed-in")
                    } else {
                        t!("location-not-signed-in")
                    },
                ),
            ],
            vec![card(
                if signed_in {
                    AppIcon::Cloud
                } else {
                    AppIcon::LogIn
                },
                &t!("location-use", service = &name),
                t!("location-switch-hint", service = from.name()),
                true,
                use_account(false),
            )],
            window,
            cx,
        );
    }
    // From this computer. A MyAnimeList account needs MyAnimeList ids
    // (decision I38); anime without one stay here, and the hint says so.
    let (uploadable, left_out) = if service == ServiceId::MyAnimeList {
        let state = model.read(cx).state();
        let (_, entries, skipped) =
            shiori_app::upload::to_mal_ids(&state.anime, state.entries.values().cloned());
        (entries.len(), skipped.len())
    } else {
        (count, 0)
    };
    let upload_hint = match left_out {
        0 => t!("location-upload-hint", service = &name),
        n => t!("location-upload-hint-left-out", service = &name, count = n),
    };
    let here = stat(
        AppIcon::Laptop,
        count.to_string(),
        t!("location-on-this-computer"),
    );
    let there = stat(
        AppIcon::Cloud,
        uploadable.to_string(),
        t!("location-can-go", service = &name),
    );
    let (stats, cards) = if count == 0 {
        (
            Vec::new(),
            vec![card(
                AppIcon::Cloud,
                &t!("location-use", service = &name),
                t!("location-switch-back"),
                true,
                use_account(false),
            )],
        )
    } else if signed_in {
        (
            vec![here, there],
            vec![
                card(
                    AppIcon::CloudUpload,
                    t!("location-upload-mine"),
                    upload_hint,
                    true,
                    use_account(true),
                ),
                card(
                    AppIcon::Cloud,
                    &t!("location-just-use", service = &name),
                    t!("location-keep-apart"),
                    false,
                    use_account(false),
                ),
            ],
        )
    } else {
        (
            vec![here, there],
            vec![card(
                AppIcon::LogIn,
                &t!("location-use", service = &name),
                t!("location-sign-in-first"),
                true,
                use_account(false),
            )],
        )
    };
    ask(
        t!("location-ask-account", service = &name),
        stats,
        cards,
        window,
        cx,
    );
}

/// Uploads the list on this computer from Settings, after asking.
pub fn ask_upload(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let (count, service) = {
        let model = model.read(cx);
        let count = model.startup.load_local_list().map_or(0, |loaded| {
            loaded
                .entries
                .values()
                .filter(|e| is_in_list(Some(e)))
                .count()
        });
        (count, model.service_name())
    };
    if count == 0 {
        model.update(cx, |model, cx| {
            model.set_status(t!("location-local-empty"), cx)
        });
        return;
    }
    let model = model.clone();
    ask(
        t!("location-ask-upload"),
        vec![
            stat(
                AppIcon::Laptop,
                count.to_string(),
                t!("location-on-this-computer"),
            ),
            stat(AppIcon::Cloud, service, t!("location-your-account")),
        ],
        vec![card(
            AppIcon::CloudUpload,
            t!("location-upload"),
            t!("location-upload-hint", service = &service),
            true,
            Rc::new(move |_, cx| model.update(cx, |model, cx| model.upload_local_list(cx))),
        )],
        window,
        cx,
    );
}
