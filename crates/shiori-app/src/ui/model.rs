//! The app model: `AppState` plus the network bridge, as one gpui entity.
//!
//! Views read from it and call its methods. Requests run on the tokio
//! runtime; their answers come back to the main thread and are applied to
//! `AppState` there, so the state is never shared across threads.

use shiori_app::{i18n, t};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::time::Duration;

use gpui::{Context, EventEmitter, SharedString, Task};
use jiff::Timestamp;
use shiori_core::{AnimeId, AnimeSettings, ListEntry, ListStatus, Relation, SearchParams};
use shiori_store::{SecretKey, Session, Settings};
use shiori_sync::anilist::AniList;
use shiori_sync::queue::{Request, Step};
use shiori_sync::sync::{SyncAction, SyncState, should_auto_process, sync_action};
use shiori_sync::{Account, PageToken, Service, ServiceError};

use shiori_app::service::ActiveService;

use shiori_app::episode_notices::{new_episode_notices, notification_text};
use shiori_app::posters;
use shiori_app::startup::Context as Startup;
use shiori_app::state::{AppEvent, AppState};
use shiori_app::undo::UndoLog;
use shiori_app::update::Release;

use super::format;
use super::library::Library;
use super::poster::Posters;
use super::tracker::{ConfirmHook, Tracker};

/// What the status bar shows.
#[derive(Debug, Clone, Default)]
pub struct Status {
    pub text: SharedString,
    pub is_error: bool,
    /// A request is in flight.
    pub busy: bool,
    /// The text describes an edit that Undo takes back, so the status line
    /// offers the button. Any later message replaces it.
    pub undoable: bool,
}

pub struct Model {
    pub startup: Startup,
    /// The account's service: synchronizing and the queue.
    service: ActiveService,
    /// AniList, for anime data of a list on this computer and for what only
    /// AniList has (relations, airing times, lookups by MyAnimeList id).
    anilist: AniList,
    runtime: tokio::runtime::Runtime,
    /// For downloads that are not service requests, such as posters.
    http: reqwest::Client,
    pub status: Status,
    /// Synchronize is running; a second click waits for it.
    pub(super) syncing: bool,
    /// Anime data is being refreshed for a local list; a second start waits.
    pub(super) refreshing: bool,
    /// The list on this computer is merged into the account's list after
    /// the next successful fetch, when the account's list is fresh.
    pub(super) pending_upload: bool,
    /// The day of the newest automatic backup of a local list.
    pub last_backup: Option<jiff::civil::Date>,
    pub posters: Posters,
    pub session: Session,
    /// A session write is scheduled.
    session_save: Option<Task<()>>,
    /// The anime shown in the inspector.
    pub selected: Option<AnimeId>,
    /// Everything selected in the list, in list order, `selected` first.
    /// More than one turns the inspector into the bulk editor.
    pub selection: Vec<AnimeId>,
    pub tracker: Tracker,
    pub library: Library,
    /// AniList relations fetched in this run, for episode numbering. Kept in
    /// memory only: suggestions need AniList anyway, and saved numberings
    /// do not depend on them.
    pub relations: HashMap<AnimeId, Vec<Relation>>,
    /// Called when an update needs the user's say; the UI decides how to
    /// ask (a notification, unless the main window is active).
    pub confirm_hook: Option<ConfirmHook>,
    /// A newer release found by the update check.
    pub update: Option<Release>,
    /// The main window has shown the notice for `update`. Kept apart from
    /// `update` because the check can find it while the window is closed to
    /// the tray; the window then shows it when it opens again.
    pub update_noticed: bool,
    /// Edits made in the app, newest last, for Undo.
    pub(super) undo: UndoLog,
}

impl EventEmitter<AppEvent> for Model {}

/// Requests from views that the main window carries out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiRequest {
    OpenAnime(AnimeId),
    /// Show the anime that is playing, on its Now playing tab.
    ShowNowPlaying(AnimeId),
    /// A file was written where the user chose: say so with a way to
    /// open its folder, instead of a full path in the status bar.
    Saved {
        title: SharedString,
        detail: SharedString,
        folder: std::path::PathBuf,
    },
    /// The update check found a newer release.
    UpdateAvailable,
}

impl EventEmitter<UiRequest> for Model {}

impl Model {
    pub fn new(startup: Startup) -> anyhow::Result<Self> {
        let service = startup.service()?;
        let anilist = startup.anilist()?;
        // One worker is enough: requests are few and mostly sequential, and
        // it keeps networking on its own thread as the design asks.
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("shiori-network")
            .enable_all()
            .build()?;
        let http = startup.network()?.client()?;
        // Losing the session loses nothing important; start from defaults.
        let session = Session::load(&startup.folders.session_file()).unwrap_or_else(|error| {
            tracing::warn!("Could not read the session: {error:#}");
            Session::default()
        });
        let last_backup = shiori_app::backup::latest(&startup.folders.backups());
        Ok(Self {
            startup,
            service,
            anilist,
            runtime,
            http,
            status: Status::default(),
            syncing: false,
            refreshing: false,
            pending_upload: false,
            last_backup,
            posters: Posters::default(),
            session,
            session_save: None,
            selected: None,
            library: Library::default(),
            tracker: Tracker::default(),
            relations: HashMap::new(),
            confirm_hook: None,
            update: None,
            update_noticed: false,
            selection: Vec::new(),
            undo: UndoLog::default(),
        })
    }

    pub fn state(&self) -> &AppState {
        &self.startup.state
    }

    pub(super) fn service(&self) -> &ActiveService {
        &self.service
    }

    pub(super) fn anilist(&self) -> &AniList {
        &self.anilist
    }

    /// Where anime data comes from: AniList for a list on this computer,
    /// whose ids are AniList's, otherwise the account's service.
    pub(super) fn catalog(&self) -> ActiveService {
        if self.state().is_local() {
            ActiveService::AniList(self.anilist.clone())
        } else {
            self.service.clone()
        }
    }

    /// Builds the service clients again, after the active service or the
    /// proxy changed. Requests already running finish on the old ones.
    pub(super) fn rebuild_clients(&mut self) -> anyhow::Result<()> {
        self.service = self.startup.service()?;
        self.anilist = self.startup.anilist()?;
        self.http = self.startup.network()?.client()?;
        Ok(())
    }

    /// MyAnimeList refreshes its token by itself during a request; the new
    /// pair has to reach the keychain before the old one is used again.
    fn store_refreshed_tokens(&mut self, cx: &mut Context<Self>) {
        if let Some(tokens) = self.service.take_refreshed_tokens()
            && let Err(error) = self.startup.store_tokens(&tokens)
        {
            tracing::error!("Could not store the refreshed token: {error:#}");
            self.set_error(t!("error-store-token", error = format!("{error:#}")), cx);
        }
    }

    pub fn service_name(&self) -> &'static str {
        self.startup.state.service.name()
    }

    pub(super) fn account(&self) -> Account {
        self.startup.account().unwrap_or_else(|error| {
            tracing::error!("Could not read the token: {error:#}");
            let accounts = &self.startup.state.accounts;
            Account {
                username: match self.startup.state.service {
                    shiori_core::ServiceId::MyAnimeList => accounts.myanimelist.username.clone(),
                    _ => accounts.anilist.username.clone(),
                },
                ..Account::default()
            }
        })
    }

    pub fn set_status(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.status.text = text.into();
        self.status.is_error = false;
        self.status.undoable = false;
        cx.notify();
    }

    pub(super) fn set_error(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.status.text = text.into();
        self.status.is_error = true;
        self.status.undoable = false;
        cx.notify();
    }

    /// Names the edit just made, with Undo beside it.
    fn set_undoable(&mut self, label: String, cx: &mut Context<Self>) {
        self.set_status(label, cx);
        self.status.undoable = true;
    }

    /// Runs `request` on the network thread and hands its result to `then`
    /// on the main thread.
    pub(super) fn request<T: Send + 'static>(
        &mut self,
        request: impl Future<Output = T> + Send + 'static,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let handle = self.runtime.spawn(request);
        self.status.busy = true;
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |this, cx| {
                this.status.busy = false;
                this.store_refreshed_tokens(cx);
                match result {
                    Ok(result) => then(this, result, cx),
                    Err(error) => {
                        this.set_error(t!("error-request", error = error.to_string()), cx)
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Shows what happened and passes the events on to the views.
    pub fn emit(&mut self, events: Vec<AppEvent>, cx: &mut Context<Self>) {
        for event in events {
            match &event {
                AppEvent::ServiceError(text) => self.set_error(text.clone(), cx),
                AppEvent::QueuedWhileSignedOut(id) => {
                    let text = t!("status-queued", title = self.state().title(*id));
                    self.set_status(text, cx);
                }
                AppEvent::AnimeDeleted { title, .. } => {
                    self.set_status(t!("status-anime-deleted", title = title), cx);
                }
                // The old entries belong to another list now; putting them
                // back would write them into this one.
                AppEvent::ListReplaced => {
                    self.undo.clear();
                    // Cached recognition belongs to the old list and its file rules.
                    if self.library.scanned {
                        self.library.recognized.clear();
                        self.scan_library(cx);
                    }
                }
                _ => {}
            }
            cx.emit(event);
        }
        cx.notify();
    }

    pub(super) fn apply(&mut self, result: anyhow::Result<Vec<AppEvent>>, cx: &mut Context<Self>) {
        match result {
            Ok(events) => self.emit(events, cx),
            // A database write failed; the in-memory state may be ahead of
            // the disk, which the user should know about.
            Err(error) => {
                tracing::error!("{error:#}");
                self.set_error(t!("error-save", error = format!("{error:#}")), cx);
            }
        }
    }

    pub(super) fn service_error(&mut self, error: ServiceError, cx: &mut Context<Self>) {
        let events = self.startup.state.apply_service_error(&error);
        self.emit(events, cx);
    }

    // ---- Edits ------------------------------------------------------------

    pub fn save_entry(&mut self, entry: ListEntry, cx: &mut Context<Self>) {
        self.save_entry_from(entry, None, cx);
    }

    pub(super) fn save_entry_from(
        &mut self,
        entry: ListEntry,
        player: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let id = entry.anime_id;
        let finished = entry.status == ListStatus::Completed
            && self.state().entries.get(&id).map(|e| e.status) != Some(ListStatus::Completed);
        // Every save from the UI is the user's own edit or the tracker's,
        // so every one can be undone.
        let result = self
            .undo
            .edit_from(&mut self.startup.state, entry, Timestamp::now(), player);
        self.apply_undoable(result, cx);
        self.queue_settled(cx);
        // Finishing a show is when its sequel is worth offering; loaded in
        // the background, the inspector shows it once it arrives.
        if finished && !self.relations.contains_key(&id) && !self.sequel_dismissed(id) {
            self.fetch_relations(id, cx, |_, result, cx| {
                if let Err(error) = result {
                    tracing::warn!("Could not load related anime: {error}");
                }
                cx.notify();
            });
        }
    }

    pub fn sequel_dismissed(&self, completed: AnimeId) -> bool {
        self.session.dismissed_sequels.contains(&completed.0)
    }

    /// Stops offering a sequel after `completed`, for good.
    pub fn dismiss_sequel(&mut self, completed: AnimeId, cx: &mut Context<Self>) {
        if !self.sequel_dismissed(completed) {
            self.session.dismissed_sequels.push(completed.0);
            self.session_changed(cx);
            cx.notify();
        }
    }

    /// Applies an edit's events, then names the edit with Undo beside it.
    /// The name comes last so that it is what the status line shows, not
    /// a "queued for update" from the events.
    fn apply_undoable(
        &mut self,
        result: anyhow::Result<(Vec<AppEvent>, Option<String>)>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok((events, label)) => {
                self.emit(events, cx);
                if let Some(label) = label {
                    self.set_undoable(label, cx);
                }
            }
            Err(error) => self.apply(Err(error), cx),
        }
    }

    /// Makes the edits until `finish_undo_group` one Undo step.
    pub fn begin_undo_group(&mut self, label: impl Into<String>) {
        self.undo.begin(label);
    }

    pub fn finish_undo_group(&mut self, cx: &mut Context<Self>) {
        if let Some(label) = self.undo.finish() {
            self.set_undoable(label, cx);
        }
    }

    pub fn redo_history(&mut self, cx: &mut Context<Self>) {
        let result = self
            .undo
            .redo_history(&mut self.startup.state, Timestamp::now());
        self.apply_undoable(result, cx);
        self.queue_settled(cx);
    }

    /// Takes back the newest edit made in the app.
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        match self.undo.undo(&mut self.startup.state, Timestamp::now()) {
            Ok(Some((label, events))) => {
                self.emit(events, cx);
                self.set_status(t!("status-undone", action = label), cx);
                self.queue_settled(cx);
            }
            Ok(None) => self.set_status(t!("status-nothing-to-undo"), cx),
            Err(error) => self.apply(Err(error), cx),
        }
    }

    /// Marks one more or one less episode watched, within 0 and the episode
    /// count. Only for anime in the list.
    pub fn step_episode(&mut self, id: AnimeId, delta: i32, cx: &mut Context<Self>) {
        let state = self.state();
        let Some(mut entry) = state
            .entries
            .get(&id)
            .filter(|e| shiori_core::entry::is_in_list(Some(e)))
            .cloned()
        else {
            return;
        };
        let max = state
            .anime
            .get(&id)
            .and_then(|a| a.episode_count)
            .unwrap_or(shiori_core::anime::MAX_EPISODE_COUNT);
        let watched = entry.watched_episodes.saturating_add_signed(delta).min(max);
        if watched != entry.watched_episodes {
            entry.watched_episodes = watched;
            self.save_entry(entry, cx);
        }
    }

    pub fn remove_entry(&mut self, id: AnimeId, cx: &mut Context<Self>) {
        let result = self
            .undo
            .remove(&mut self.startup.state, id, Timestamp::now());
        self.apply_undoable(result, cx);
        self.queue_settled(cx);
    }

    /// Edits are sent right away for now. The 10 second settle timer that
    /// collects edits made in a row comes with the tracking work.
    fn queue_settled(&mut self, cx: &mut Context<Self>) {
        let has_token = self.account().token.is_some();
        if should_auto_process(
            self.state().settings.sync_enabled,
            self.state().signed_in,
            has_token,
        ) {
            self.synchronize(cx);
        }
    }

    pub fn save_anime_settings(&mut self, settings: AnimeSettings, cx: &mut Context<Self>) {
        let result = self.startup.state.save_anime_settings(settings);
        self.apply(result, cx);
    }

    // ---- History and queue ------------------------------------------------

    pub fn remove_history(&mut self, id: i64, cx: &mut Context<Self>) {
        let result = self.startup.state.remove_history(id);
        self.apply(result, cx);
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        let result = self.startup.state.clear_history();
        self.apply(result, cx);
    }

    pub fn clear_queue(&mut self, cx: &mut Context<Self>) {
        // Synchronize may be between two requests, with none in flight; a
        // cleared queue would then end it halfway without a word.
        if self.syncing {
            self.set_error(t!("status-wait-sync"), cx);
            return;
        }
        let result = self.startup.state.clear_queue();
        self.apply(result, cx);
    }

    /// Fetches the anime again. "Not found" means the service removed it.
    pub fn refresh_anime(&mut self, id: AnimeId, cx: &mut Context<Self>) {
        let service = self.catalog();
        let title = self.state().title(id);
        self.set_status(t!("status-refreshing", title = &title), cx);
        self.request(
            async move { service.fetch_anime(id).await },
            cx,
            move |this, result, cx| match result {
                Ok(anime) => {
                    let result = this.startup.state.store_anime(vec![anime]);
                    this.apply(result, cx);
                    this.set_status(t!("status-refreshed", title = &title), cx);
                    this.load_poster(id, true, cx);
                }
                Err(ServiceError::NotFound) => {
                    let result = this.startup.state.invalidate_anime(id);
                    this.apply(result, cx);
                }
                Err(error) => this.service_error(error, cx),
            },
        );
    }

    // ---- Settings -----------------------------------------------------------

    /// Stores changed settings and applies them. `proxy_password` is `None`
    /// when the password was left as it was.
    pub fn apply_settings(
        &mut self,
        mut settings: Settings,
        proxy_password: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let before = self.state().settings.clone();
        // Where the list lives, and on which service, changes only with
        // `move_list` and `use_account`, which also open the other database;
        // a settings draft made before a move must not undo it.
        settings.list = before.list;
        settings.service = before.service;
        if let Err(error) = self.startup.settings_file.save(&settings) {
            self.set_error(t!("error-save-settings", error = format!("{error:#}")), cx);
            return;
        }
        if let Some(password) = &proxy_password {
            let result = if password.is_empty() {
                self.startup.secrets.delete(SecretKey::ProxyPassword)
            } else {
                self.startup.secrets.set(SecretKey::ProxyPassword, password)
            };
            if let Err(error) = result {
                self.set_error(t!("error-proxy-password", error = error.to_string()), cx);
            }
        }
        let proxy_changed = before.proxy != settings.proxy || proxy_password.is_some();
        if before.language != settings.language {
            i18n::set_language(i18n::language_for_setting(settings.language.as_deref()));
            // Text is translated as views render, so a redraw switches most of
            // it; what was built once (tray menu, text box hints) follows on
            // the next start.
            cx.refresh_windows();
        }
        self.startup.state.settings = settings;
        // The HTTP clients are built with the proxy, so a new proxy needs new
        // clients. Requests already running finish on the old ones.
        if proxy_changed && let Err(error) = self.rebuild_clients() {
            self.set_error(t!("error-proxy", error = format!("{error:#}")), cx);
        }
        let detection_changed = before.detection_enabled != self.state().settings.detection_enabled
            || before.detection_interval_ms != self.state().settings.detection_interval_ms;
        if detection_changed {
            self.detection_settings_changed(cx);
        }
        if !before.check_for_updates && self.state().settings.check_for_updates {
            self.check_for_update(cx);
        }
        // A scan of the old folders would show the wrong tree.
        if before.library_folders != self.state().settings.library_folders && self.library.scanned {
            self.scan_library(cx);
        }
        self.emit(vec![AppEvent::SettingsChanged], cx);
    }

    /// Flips one on/off setting, such as "Enable synchronization".
    pub fn toggle_setting(&mut self, flip: fn(&mut Settings), cx: &mut Context<Self>) {
        let mut settings = self.state().settings.clone();
        flip(&mut settings);
        self.apply_settings(settings, None, cx);
    }

    /// Looks for a newer release, when the setting allows it. Not through
    /// `request`, which shows a busy state and failures in the status bar:
    /// the user did not ask for this check, so a failed one is only logged.
    pub fn check_for_update(&mut self, cx: &mut Context<Self>) {
        if !self.state().settings.check_for_updates {
            return;
        }
        let http = self.http.clone();
        let handle = self
            .runtime
            .spawn(async move { shiori_app::update::check(&http).await });
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(Some(release))) => {
                    // The daily check finds the same release again; say so
                    // once per version, not once per day.
                    if this.update.as_ref() != Some(&release) {
                        tracing::info!("Shiori {} is available", release.version);
                        this.update = Some(release);
                        this.update_noticed = false;
                        cx.emit(UiRequest::UpdateAvailable);
                        cx.notify();
                    }
                }
                Ok(Ok(None)) => {}
                Ok(Err(error)) => tracing::warn!("Could not check for updates: {error:#}"),
                Err(error) => tracing::warn!("Could not check for updates: {error}"),
            });
        })
        .detach();
    }

    /// Writes the list as Markdown and says how it went.
    pub fn export_markdown(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        let text = shiori_app::export::markdown(self.state());
        match std::fs::write(&path, text) {
            Ok(()) => self.set_status(t!("status-exported", path = path.display().to_string()), cx),
            Err(error) => {
                tracing::error!("Could not export list to {}: {error}", path.display());
                self.set_error(t!("error-export", path = path.display().to_string()), cx);
            }
        }
    }

    // ---- Search -------------------------------------------------------------

    /// Runs one search page. Found anime are stored like any other anime, so
    /// that the views and the details window can show them. `done` gets the
    /// ids in the service's order and the next page, or `None` on failure.
    pub fn search(
        &mut self,
        params: SearchParams,
        page: Option<PageToken>,
        cx: &mut Context<Self>,
        done: impl FnOnce(Option<(Vec<AnimeId>, Option<PageToken>)>, &mut gpui::App) + 'static,
    ) {
        let service = self.catalog();
        self.set_status(t!("status-searching"), cx);
        self.request(
            async move { service.search(&params, page).await },
            cx,
            move |this, result, cx| match result {
                Ok(page) => {
                    let ids: Vec<AnimeId> = page.anime.iter().map(|a| a.id).collect();
                    let result = this.startup.state.store_anime(page.anime);
                    this.apply(result, cx);
                    this.set_status(t!("status-found", count = ids.len()), cx);
                    // Deferred because the model is still being updated
                    // here, and callers read it back to show the results;
                    // reading it now panics with a double lease.
                    cx.defer(move |cx| done(Some((ids, page.next)), cx));
                }
                Err(error) => {
                    this.service_error(error, cx);
                    cx.defer(move |cx| done(None, cx));
                }
            },
        );
    }

    // ---- Posters ------------------------------------------------------------

    /// Reads the cached poster, or downloads it when it is missing,
    /// outdated, or `force` is set.
    pub fn load_poster(&mut self, id: AnimeId, force: bool, cx: &mut Context<Self>) {
        let Some(anime) = self.state().anime.get(&id).cloned() else {
            return;
        };
        if !self.posters.pending.insert(id) {
            return;
        }
        let folder = self
            .startup
            .folders
            .poster_folder(self.state().catalog_service());
        let client = self.http.clone();
        let today = format::today_in_japan();
        let task = self.runtime.spawn(async move {
            let cached = posters::cached_file(&folder, id);
            let written = cached
                .as_ref()
                .and_then(|path| path.metadata().ok()?.modified().ok())
                .and_then(|time| jiff::Timestamp::try_from(time).ok());
            let fresh = written.is_some_and(|written| {
                !posters::is_outdated(&anime, written, jiff::Timestamp::now(), today)
            });
            if (fresh && !force) || anime.image_url.is_empty() {
                if let Some(path) = &cached {
                    return std::fs::read(path).map_err(|e| e.to_string());
                }
                return Err("no image address".to_owned());
            }
            let download = async {
                let response = client.get(&anime.image_url).send().await?;
                response.error_for_status()?.bytes().await
            };
            match download.await {
                Ok(bytes) => {
                    posters::store(&folder, id, &bytes).map_err(|e| e.to_string())?;
                    Ok(bytes.to_vec())
                }
                // An old poster is better than none.
                Err(error) => match &cached {
                    Some(path) => std::fs::read(path).map_err(|e| e.to_string()),
                    None => Err(error.to_string()),
                },
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.posters.pending.remove(&id);
                match result {
                    Ok(Ok(bytes)) => {
                        this.posters.remove(id);
                        this.posters.insert(id, bytes);
                    }
                    Ok(Err(error)) => {
                        tracing::debug!("No poster for {id}: {error}");
                        this.posters.failed.insert(id);
                    }
                    Err(error) => {
                        tracing::error!("Poster task failed: {error}");
                        this.posters.failed.insert(id);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ---- Session ------------------------------------------------------------

    /// Writes the session soon, at most once per second however often it
    /// changes, since dragging a divider changes it on every frame.
    pub fn session_changed(&mut self, cx: &mut Context<Self>) {
        if self.session_save.is_some() {
            return;
        }
        self.session_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let _ = this.update(cx, |this, _| {
                this.session_save = None;
                this.save_session();
            });
        }));
    }

    pub fn save_session(&mut self) {
        if let Err(error) = self.session.save(&self.startup.folders.session_file()) {
            tracing::error!("Could not save the session: {error:#}");
        }
    }

    pub fn set_inspector_width(&mut self, width: f32, cx: &mut Context<Self>) {
        if self.session.inspector_width != Some(width) {
            self.session.inspector_width = Some(width);
            self.session_changed(cx);
        }
    }

    pub fn set_inspector_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
        if self.session.inspector_hidden != hidden {
            self.session.inspector_hidden = hidden;
            self.session_changed(cx);
            cx.notify();
        }
    }

    // ---- New episode notifications ---------------------------------------

    /// Announces episodes aired since the last look. With notifications
    /// off it still keeps count, so turning them on later does not bring a
    /// pile of old news.
    pub fn check_new_episodes(&mut self, cx: &mut Context<Self>) {
        let mut seen: BTreeMap<AnimeId, u32> = self
            .session
            .seen_episodes
            .iter()
            .filter_map(|(id, &episode)| Some((AnimeId(id.parse().ok()?), episode)))
            .collect();
        let notices = new_episode_notices(self.state(), Timestamp::now(), &mut seen);
        let stored: BTreeMap<String, u32> = seen
            .into_iter()
            .map(|(id, episode)| (id.0.to_string(), episode))
            .collect();
        if stored != self.session.seen_episodes {
            self.session.seen_episodes = stored;
            self.session_changed(cx);
        }
        if self.state().settings.notify_new_episodes
            && let Some((summary, body)) = notification_text(self.state(), &notices)
        {
            super::notify(summary, body);
        }
    }

    // ---- Selection ----------------------------------------------------------

    /// The anime the inspector shows.
    pub fn select(&mut self, id: AnimeId, cx: &mut Context<Self>) {
        self.select_many(vec![id], cx);
    }

    /// Several anime selected in a list; the first is the one shown.
    pub fn select_many(&mut self, ids: Vec<AnimeId>, cx: &mut Context<Self>) {
        let first = ids.first().copied();
        if self.selected != first || self.selection != ids {
            self.selected = first;
            self.selection = ids;
            cx.notify();
        }
    }

    /// Asks the main window to show an anime: in the inspector, or as a full
    /// page when the inspector is hidden or the window is narrow.
    pub fn open_anime(&mut self, id: AnimeId, cx: &mut Context<Self>) {
        self.select(id, cx);
        cx.emit(UiRequest::OpenAnime(id));
    }

    /// Asks the main window to show the playing anime and why it matched.
    pub fn show_now_playing(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = super::now_playing::playing_anime(self) {
            self.select(id, cx);
            cx.emit(UiRequest::ShowNowPlaying(id));
        }
    }

    // ---- Synchronize --------------------------------------------------------

    pub fn synchronize(&mut self, cx: &mut Context<Self>) {
        // A local list has no service to synchronize with; what it can
        // still get from the service is fresh anime data.
        if self.state().is_local() {
            self.refresh_anime_data(true, cx);
            return;
        }
        if self.syncing {
            return;
        }
        self.syncing = true;
        self.sync_step(cx);
    }

    fn sync_done(&mut self, cx: &mut Context<Self>) {
        self.syncing = false;
        // The sync ended without a fetch, so there was no fresh list to
        // merge into. Uploading later, by surprise, would be worse.
        if std::mem::take(&mut self.pending_upload) {
            self.set_error(t!("error-upload-unreachable"), cx);
        }
        if let Err(error) = self.startup.save_accounts() {
            tracing::error!("Could not save accounts: {error:#}");
        }
        cx.notify();
    }

    fn sync_step(&mut self, cx: &mut Context<Self>) {
        let account = self.account();
        let name = self.service_name();
        let action = sync_action(SyncState {
            signed_in: self.state().signed_in,
            has_token: account.token.is_some(),
            has_username: !account.username.is_empty(),
            queue_empty: self.state().queue.is_empty(),
        });
        let service = self.service.clone();
        match action {
            SyncAction::NotSetUp => {
                self.set_status(t!("status-no-account", service = name), cx);
                self.sync_done(cx);
            }
            SyncAction::Authenticate => {
                self.set_status(t!("sync-authenticating", service = name), cx);
                self.request(
                    async move { service.authenticate(&account).await },
                    cx,
                    |this, result, cx| match result {
                        Ok(info) => {
                            let events = this.startup.state.apply_sign_in(&info);
                            this.set_status(t!("sync-logged-in", user = &info.username), cx);
                            this.emit(events, cx);
                            this.sync_step(cx);
                        }
                        Err(error) => {
                            this.service_error(error, cx);
                            this.sync_done(cx);
                        }
                    },
                );
            }
            SyncAction::ProcessQueue => self.process_queue(cx),
            SyncAction::FetchList => {
                self.set_status(t!("sync-synchronizing", service = name), cx);
                self.request(
                    async move { service.fetch_list(&account, &|_, _| {}).await },
                    cx,
                    |this, result, cx| {
                        let mut uploaded = false;
                        match result {
                            Ok(list) => {
                                let result = this.startup.state.apply_list(list);
                                this.apply(result, cx);
                                if !this.status.is_error {
                                    this.set_status(t!("status-synchronized"), cx);
                                }
                                this.borrow_airing_times(cx);
                                if std::mem::take(&mut this.pending_upload) {
                                    uploaded = this.upload_now(cx);
                                }
                            }
                            Err(error) => this.service_error(error, cx),
                        }
                        this.sync_done(cx);
                        // The merge only queued the changes; this sends them.
                        if uploaded {
                            this.synchronize(cx);
                        }
                    },
                );
            }
        }
    }

    fn process_queue(&mut self, cx: &mut Context<Self>) {
        let (step, events) = match self.startup.state.queue_next() {
            Ok(next) => next,
            Err(error) => {
                self.apply(Err(error), cx);
                self.sync_done(cx);
                return;
            }
        };
        self.emit(events, cx);
        let request = match step {
            // Everything was sent: fetch the list so that changes made
            // elsewhere show up too.
            Step::Idle if self.state().queue.is_empty() => return self.sync_step(cx),
            Step::Idle | Step::Authenticate => return self.sync_done(cx),
            Step::Send(request) => request,
        };
        let title = self.state().title(request.anime_id());
        let account = self.account();
        let service = self.service.clone();
        let text = match &request {
            Request::Add { .. } => t!("sync-adding", title = &title),
            Request::Update { .. } => t!("sync-updating", title = &title),
            Request::Delete { .. } => t!("sync-deleting", title = &title),
        };
        self.set_status(text, cx);
        self.request(
            async move {
                match request {
                    Request::Add { entry, dirty } => {
                        service.add_entry(&account, &entry, dirty).await
                    }
                    Request::Update { entry, dirty } => {
                        service.update_entry(&account, &entry, dirty).await
                    }
                    Request::Delete { entry } => {
                        service.delete_entry(&account, &entry).await.map(|()| None)
                    }
                }
            },
            cx,
            |this, answer, cx| {
                let failed = answer.is_err();
                let result = this.startup.state.queue_finished(answer);
                this.apply(result, cx);
                if failed {
                    this.sync_done(cx);
                } else {
                    this.process_queue(cx);
                }
            },
        );
    }

    // ---- Account --------------------------------------------------------------

    /// Checks a pasted token and stores it when AniList accepts it.
    pub fn sign_in(&mut self, token: String, cx: &mut Context<Self>) {
        let service = self.service.clone();
        let account = Account {
            username: String::new(),
            token: Some(token.clone()),
            refresh_token: None,
        };
        self.set_status(t!("sync-authenticating", service = self.service_name()), cx);
        self.request(
            async move { service.authenticate(&account).await },
            cx,
            move |this, result, cx| match result {
                Ok(info) => {
                    if let Err(error) = this.startup.secrets.set(SecretKey::AniListToken, &token) {
                        this.set_error(t!("error-store-token", error = error.to_string()), cx);
                        return;
                    }
                    let events = this.startup.state.apply_sign_in(&info);
                    if let Err(error) = this.startup.save_accounts() {
                        tracing::error!("Could not save accounts: {error:#}");
                    }
                    this.set_status(t!("sync-logged-in", user = &info.username), cx);
                    this.emit(events, cx);
                    this.synchronize(cx);
                }
                Err(error) => this.service_error(error, cx),
            },
        );
    }
}
