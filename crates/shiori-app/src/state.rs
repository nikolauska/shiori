//! `AppState`, the single owner of the in-memory data.
//!
//! Every change goes through a method here. The method updates memory,
//! writes to the database, and returns what happened as `AppEvent`s for the
//! UI to react to.

use crate::t;
use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use jiff::Timestamp;
use shiori_core::anime::preferred_title;
use shiori_core::entry::changed_fields;
use shiori_core::recognition::{
    Numbering, NumberingError, NumberingSequence, TitleIndex, link_title,
};
use shiori_core::{Anime, AnimeId, AnimeSettings, FuzzyDate, HistoryItem, ListEntry, ServiceId};
use shiori_store::{Accounts, Database, ListLocation, Settings};
use shiori_sync::queue::{Reconcile, Step};
use shiori_sync::sync::entries_to_prune;
use shiori_sync::{AccountInfo, FetchedList, SavedEntry, ServiceError, SyncQueue};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum AppEvent {
    AnimeUpdated(AnimeId),
    AnimeDeleted {
        id: AnimeId,
        title: String,
    },
    EntryUpdated(AnimeId),
    EntryDeleted(AnimeId),
    QueueChanged,
    HistoryChanged,
    AnimeSettingsUpdated(AnimeId),
    /// A remembered numbering was saved or forgotten.
    NumberingChanged,
    /// The user changed settings; titles and their order may differ.
    SettingsChanged,
    QueueProcessing(AnimeId),
    QueuedWhileSignedOut(AnimeId),
    AuthenticationChanged(bool),
    ListFetched,
    /// Another list was opened (the user moved it between this computer and
    /// an account); everything shown may differ.
    ListReplaced,
    ServiceError(String),
}

#[derive(Debug)]
pub struct AppState {
    pub service: ServiceId,
    db: Database,
    pub anime: BTreeMap<AnimeId, Anime>,
    pub entries: BTreeMap<AnimeId, ListEntry>,
    pub anime_settings: BTreeMap<AnimeId, AnimeSettings>,
    pub file_matches: BTreeMap<PathBuf, AnimeId>,
    pub history: Vec<HistoryItem>,
    pub queue: SyncQueue,
    pub title_index: TitleIndex,
    /// Remembered episode numbering, used by recognition.
    pub numbering: Numbering,
    pub settings: Settings,
    pub accounts: Accounts,
    /// Set by a successful sign-in in this run; never stored.
    pub signed_in: bool,
}

impl AppState {
    pub fn new(db: Database, settings: Settings, accounts: Accounts) -> Result<Self> {
        let mut state = Self {
            service: settings.service,
            db,
            anime: BTreeMap::new(),
            entries: BTreeMap::new(),
            anime_settings: BTreeMap::new(),
            file_matches: BTreeMap::new(),
            history: Vec::new(),
            queue: SyncQueue::new(Vec::new()),
            title_index: TitleIndex::default(),
            numbering: Numbering::default(),
            settings,
            accounts,
            signed_in: false,
        };
        state.load()?;
        Ok(state)
    }

    /// Reads everything from the database again.
    fn load(&mut self) -> Result<()> {
        let loaded = self.db.load_all()?;
        self.title_index =
            TitleIndex::build(loaded.anime.values(), |id| loaded.anime_settings.get(&id));
        self.anime = loaded.anime;
        self.entries = loaded.entries;
        self.anime_settings = loaded.anime_settings;
        self.file_matches = loaded.file_matches;
        self.history = loaded.history;
        self.queue = SyncQueue::new(loaded.queue);
        self.numbering = Numbering::new(loaded.numbering);
        Ok(())
    }

    pub fn set_file_match(&mut self, path: &Path, id: Option<AnimeId>) -> Result<()> {
        self.db.set_file_match(path, id)?;
        if let Some(id) = id {
            self.file_matches.insert(path.to_owned(), id);
        } else {
            self.file_matches.remove(path);
        }
        Ok(())
    }

    /// Writes everything to `path`.
    pub fn back_up(&self, path: &std::path::Path) -> Result<()> {
        self.db.backup_to(path)?;
        Ok(())
    }

    /// Replaces everything with the backup at `path`. A file that is not a
    /// backup changes nothing.
    pub fn restore(&mut self, path: &std::path::Path) -> Result<()> {
        self.db.restore_from(path)?;
        self.load()
    }

    /// The list lives on this computer only: nothing is queued or sent.
    pub fn is_local(&self) -> bool {
        self.settings.list == Some(ListLocation::Local)
    }

    /// The service whose ids and anime data the list uses: AniList for a list
    /// on this computer, otherwise the account's service.
    pub fn catalog_service(&self) -> ServiceId {
        if self.is_local() {
            ServiceId::AniList
        } else {
            self.service
        }
    }

    /// The title to show, or the id when the anime is not known yet.
    /// Why a numbering cannot be saved, for the user.
    pub fn numbering_message(&self, error: &NumberingError) -> String {
        let title = |id: AnimeId| self.title(id);
        match error {
            NumberingError::NoEntries => t!("numbering-error-empty"),
            NumberingError::RootMissing => t!("numbering-error-root"),
            NumberingError::Duplicate(id) => t!("numbering-error-twice", title = title(*id)),
            NumberingError::Backwards(id) => t!("numbering-error-backwards", title = title(*id)),
            NumberingError::TooLong {
                anime,
                numbers,
                count,
            } => t!(
                "numbering-error-too-long",
                title = title(*anime),
                numbers = *numbers,
                count = *count
            ),
            NumberingError::Overlap(a, b) => {
                t!(
                    "numbering-error-overlap",
                    first = title(*a),
                    second = title(*b)
                )
            }
            NumberingError::InOtherSequence(id) => {
                t!("numbering-error-other", title = title(*id))
            }
        }
    }

    pub fn title(&self, id: AnimeId) -> String {
        match self.anime.get(&id) {
            Some(anime) => preferred_title(
                anime,
                self.anime_settings.get(&id),
                self.settings.title_language,
            )
            .to_owned(),
            None => format!("#{id}"),
        }
    }

    /// Stores an edited entry and queues the changed fields.
    pub fn save_entry(&mut self, mut entry: ListEntry, now: Timestamp) -> Result<Vec<AppEvent>> {
        let id = entry.anime_id;
        // Entries are shown and recognized through their anime, and the
        // database enforces it too, so the anime must be stored first.
        if !self.anime.contains_key(&id) {
            anyhow::bail!("anime {id} is not in the database");
        }
        let before = self.entries.get(&id);
        // Adding back an entry whose delete is still queued: the service may
        // already have deleted it, so every field has to be sent again.
        let dirty = match before {
            Some(old) if old.pending_delete => changed_fields(None, &entry),
            old => changed_fields(old, &entry),
        };
        let was_pending_delete = before.is_some_and(|e| e.pending_delete);
        entry.pending_delete = false;
        if dirty.is_empty() && !was_pending_delete && before == Some(&entry) {
            return Ok(Vec::new());
        }
        entry.last_updated = now;
        self.db.upsert_entries(std::slice::from_ref(&entry))?;
        self.entries.insert(id, entry);
        let mut events = vec![AppEvent::EntryUpdated(id)];
        // A local list has no service to tell, so a queue would only grow.
        if !dirty.is_empty() && !self.is_local() {
            let item = self.queue.push(id, dirty, now).clone();
            self.db.upsert_queue_item(&item)?;
            events.extend(self.queued_events(id));
        }
        Ok(events)
    }

    /// Stores a change the user made, by hand or by playing an episode. Like
    /// `save_entry`, but an episode count that went up is added to history.
    /// Imports and uploads use `save_entry`, because copying a list is not
    /// watching it and would bury real history under hundreds of rows.
    pub fn edit_entry(&mut self, entry: ListEntry, now: Timestamp) -> Result<Vec<AppEvent>> {
        self.edit_entry_from(entry, now, None)
    }

    pub fn edit_entry_from(
        &mut self,
        entry: ListEntry,
        now: Timestamp,
        player: Option<&str>,
    ) -> Result<Vec<AppEvent>> {
        let id = entry.anime_id;
        let episode = entry.watched_episodes;
        // An entry waiting to be deleted is gone as far as the user knows,
        // so adding it back counts from zero.
        let before = self
            .entries
            .get(&id)
            .filter(|e| !e.pending_delete)
            .map_or(0, |e| e.watched_episodes);
        let mut events = self.save_entry(entry, now)?;
        if episode > before {
            let history_id = self
                .db
                .add_progress(id, episode, now, Some(before), player)?;
            self.history.push(HistoryItem {
                previous: Some(before),
                player: player.map(str::to_owned),
                id: history_id,
                anime_id: id,
                episode,
                time: now,
            });
            events.push(AppEvent::HistoryChanged);
        }
        Ok(events)
    }

    /// Marks an entry for deletion; it disappears locally once the service
    /// confirms.
    pub fn remove_entry(&mut self, id: AnimeId, now: Timestamp) -> Result<Vec<AppEvent>> {
        if !self.entries.contains_key(&id) {
            return Ok(Vec::new());
        }
        // Nothing has to confirm a local removal, so it happens at once.
        if self.is_local() {
            self.db.delete_entry(id)?;
            self.entries.remove(&id);
            return Ok(vec![AppEvent::EntryDeleted(id)]);
        }
        let Some(entry) = self.entries.get_mut(&id) else {
            return Ok(Vec::new());
        };
        entry.pending_delete = true;
        self.db.upsert_entries(std::slice::from_ref(entry))?;
        let item = self.queue.push_delete(id, now).clone();
        self.db.upsert_queue_item(&item)?;
        let mut events = vec![AppEvent::EntryUpdated(id)];
        events.extend(self.queued_events(id));
        Ok(events)
    }

    fn queued_events(&self, id: AnimeId) -> Vec<AppEvent> {
        let mut events = vec![AppEvent::QueueChanged];
        if !self.signed_in {
            events.push(AppEvent::QueuedWhileSignedOut(id));
        }
        events
    }

    pub fn store_anime(&mut self, items: Vec<Anime>) -> Result<Vec<AppEvent>> {
        self.db.upsert_anime(&items)?;
        let mut events = Vec::with_capacity(items.len());
        for anime in items {
            self.title_index
                .update(&anime, self.anime_settings.get(&anime.id));
            events.push(AppEvent::AnimeUpdated(anime.id));
            self.anime.insert(anime.id, anime);
        }
        Ok(events)
    }

    pub fn apply_sign_in(&mut self, info: &AccountInfo) -> Vec<AppEvent> {
        self.signed_in = true;
        match self.service {
            ServiceId::AniList => {
                self.accounts.anilist.username = info.username.clone();
                self.accounts.anilist.rating_system = info.rating_system.clone();
            }
            ServiceId::MyAnimeList => self.accounts.myanimelist.username = info.username.clone(),
            ServiceId::Kitsu => {
                self.accounts.kitsu.username = info.username.clone();
                self.accounts.kitsu.user_id = info.user_id.clone();
                self.accounts.kitsu.rating_system = info.rating_system.clone();
            }
        }
        vec![AppEvent::AuthenticationChanged(true)]
    }

    /// Any service error. A rejected token also signs the user out, so the
    /// next sync asks for a new one instead of failing the same way.
    pub fn apply_service_error(&mut self, error: &ServiceError) -> Vec<AppEvent> {
        tracing::error!("[{}] {error}", self.service.name());
        let mut events = vec![AppEvent::ServiceError(error.to_string())];
        if matches!(error, ServiceError::Unauthorized(_)) && self.signed_in {
            self.signed_in = false;
            events.push(AppEvent::AuthenticationChanged(false));
        }
        events
    }

    /// Stores a fetched list and prunes entries the service no longer has.
    pub fn apply_list(&mut self, list: FetchedList) -> Result<Vec<AppEvent>> {
        let mut events = self.store_anime(list.anime)?;
        let fetched: HashSet<AnimeId> = list.entries.iter().map(|e| e.anime_id).collect();
        // A queued entry has local edits the service has not seen yet;
        // replacing it with the fetched version would lose them.
        let entries: Vec<ListEntry> = list
            .entries
            .into_iter()
            .filter(|e| !self.queue.contains(e.anime_id))
            .collect();
        self.db.upsert_entries(&entries)?;
        for entry in entries {
            events.push(AppEvent::EntryUpdated(entry.anime_id));
            self.entries.insert(entry.anime_id, entry);
        }
        let pruned = entries_to_prune(self.entries.keys().copied(), &fetched, &self.queue);
        for id in pruned {
            self.db.delete_entry(id)?;
            self.entries.remove(&id);
            events.push(AppEvent::EntryDeleted(id));
        }
        events.push(AppEvent::ListFetched);
        Ok(events)
    }

    /// The service says the anime no longer exists.
    pub fn invalidate_anime(&mut self, id: AnimeId) -> Result<Vec<AppEvent>> {
        // A queued edit means the user still cares about it; keep it until
        // the queue has dealt with it.
        if self.queue.contains(id) || !self.anime.contains_key(&id) {
            return Ok(Vec::new());
        }
        let title = self.title(id);
        self.db.delete_anime(id)?;
        self.file_matches.retain(|_, matched| *matched != id);
        self.anime.remove(&id);
        self.title_index.remove(id);
        let mut events = Vec::new();
        if self.entries.remove(&id).is_some() {
            events.push(AppEvent::EntryDeleted(id));
        }
        tracing::info!("Anime removed from database: {title}");
        events.push(AppEvent::AnimeDeleted { id, title });
        Ok(events)
    }

    /// The next queue step; items whose entry is gone are dropped from the
    /// database as well.
    pub fn queue_next(&mut self) -> Result<(Step, Vec<AppEvent>)> {
        let next = self.queue.next(&self.entries, self.signed_in);
        let mut events = Vec::new();
        for id in &next.dropped {
            self.db.delete_queue_item(*id)?;
        }
        if !next.dropped.is_empty() {
            events.push(AppEvent::QueueChanged);
        }
        if let Step::Send(request) = &next.step {
            events.push(AppEvent::QueueProcessing(request.anime_id()));
        }
        Ok((next.step, events))
    }

    /// Applies the answer to the request in flight.
    pub fn queue_finished(
        &mut self,
        answer: Result<Option<SavedEntry>, ServiceError>,
    ) -> Result<Vec<AppEvent>> {
        let id = self.queue_id()?;
        let (answer, anime) = match answer {
            Ok(Some(saved)) => (Ok(Some(saved.entry)), saved.anime),
            Ok(None) => (Ok(None), None),
            Err(error) => (Err(error), None),
        };
        let mut out = self.store_anime(anime.into_iter().collect())?;
        let error = answer.as_ref().err().cloned();
        let finished = self
            .queue
            .finish(answer.map_err(|e| e.to_string()), self.entries.get(&id));
        match finished.reconcile {
            Reconcile::Nothing => {}
            Reconcile::DeleteLocal => {
                self.db.delete_entry(id)?;
                self.entries.remove(&id);
                out.push(AppEvent::EntryDeleted(id));
            }
            Reconcile::ClearServiceId => self.update_local(id, &mut out, |e| e.id = None)?,
            Reconcile::CopyServiceId(service_id) => {
                self.update_local(id, &mut out, |e| e.id = Some(service_id))?
            }
            Reconcile::Store(entry) => {
                self.db.upsert_entries(std::slice::from_ref(&entry))?;
                self.entries.insert(id, entry);
                out.push(AppEvent::EntryUpdated(id));
            }
        }
        match &finished.item {
            Some(item) => self.db.upsert_queue_item(item)?,
            None => self.db.delete_queue_item(id)?,
        }
        out.push(AppEvent::QueueChanged);
        if let Some(error) = error {
            out.extend(self.apply_service_error(&error));
        }
        Ok(out)
    }

    /// Removes one history item. The list entry is left as it is.
    pub fn remove_history(&mut self, id: i64) -> Result<Vec<AppEvent>> {
        self.db.delete_history(id)?;
        self.history.retain(|item| item.id != id);
        Ok(vec![AppEvent::HistoryChanged])
    }

    pub fn clear_history(&mut self) -> Result<Vec<AppEvent>> {
        self.db.clear_history()?;
        self.history.clear();
        Ok(vec![AppEvent::HistoryChanged])
    }

    /// Drops every unsent change. Local entries keep their edited values
    /// until the next list fetch replaces them with the service's.
    pub fn clear_queue(&mut self) -> Result<Vec<AppEvent>> {
        // The answer to a request in flight would find no item to finish.
        if self.queue.in_flight().is_some() {
            anyhow::bail!("the queue is being sent");
        }
        self.db.clear_queue()?;
        self.queue.clear();
        Ok(vec![AppEvent::QueueChanged])
    }

    /// Stores per-anime settings and updates the title index, since the
    /// user's synonyms are used for recognition.
    pub fn save_anime_settings(&mut self, settings: AnimeSettings) -> Result<Vec<AppEvent>> {
        let id = settings.id;
        if self.anime_settings.get(&id) == Some(&settings) {
            return Ok(Vec::new());
        }
        self.db.upsert_anime_settings(&settings)?;
        self.anime_settings.insert(id, settings);
        if let Some(anime) = self.anime.get(&id) {
            self.title_index.update(anime, self.anime_settings.get(&id));
        }
        Ok(vec![AppEvent::AnimeSettingsUpdated(id)])
    }

    /// Remembers `title` as an alternative title of `id`, taking it from any
    /// other anime it was linked to, so files with that title match `id`
    /// from now on.
    pub fn link_title(
        &mut self,
        id: AnimeId,
        title: &str,
        date: FuzzyDate,
    ) -> Result<Vec<AppEvent>> {
        let mut events = Vec::new();
        for settings in link_title(&self.anime_settings, id, title, date) {
            events.extend(self.save_anime_settings(settings)?);
        }
        Ok(events)
    }

    /// Validates and saves a remembered numbering, then uses it. On any
    /// failure the previous numbering stays as it was. Returns the saved
    /// sequence, with its id.
    pub fn save_numbering(
        &mut self,
        mut sequence: NumberingSequence,
    ) -> Result<(NumberingSequence, Vec<AppEvent>)> {
        let anime = &self.anime;
        sequence
            .validate(
                |id| anime.get(&id).and_then(|a| a.episode_count),
                &self.numbering,
            )
            .map_err(|error| anyhow::anyhow!(self.numbering_message(&error)))?;
        // Whole seconds, as stored, so memory and database agree.
        sequence.saved = Timestamp::from_second(Timestamp::now().as_second())?;
        sequence.id = self.db.save_numbering(&sequence)?;
        // Only after the write: a failed save must not change recognition.
        self.numbering.insert(sequence.clone());
        Ok((sequence, vec![AppEvent::NumberingChanged]))
    }

    /// Forgets a remembered numbering. Anime, list and history stay.
    pub fn forget_numbering(&mut self, id: i64) -> Result<Vec<AppEvent>> {
        self.db.delete_numbering(id)?;
        self.numbering.remove(id);
        Ok(vec![AppEvent::NumberingChanged])
    }

    /// Writes this list to `path` as a list kept on this computer only.
    pub fn copy_as_local(&self, path: &std::path::Path) -> Result<()> {
        self.db.copy_as_local(path)?;
        Ok(())
    }

    /// What is in the database, to check that changes were written through.
    #[cfg(test)]
    pub fn stored(&self) -> shiori_store::Loaded {
        self.db.load_all().unwrap()
    }

    fn queue_id(&self) -> Result<AnimeId> {
        self.queue
            .in_flight()
            .ok_or_else(|| anyhow::anyhow!("no queue request in flight"))
    }

    fn update_local(
        &mut self,
        id: AnimeId,
        events: &mut Vec<AppEvent>,
        change: impl FnOnce(&mut ListEntry),
    ) -> Result<()> {
        if let Some(entry) = self.entries.get_mut(&id) {
            change(entry);
            self.db.upsert_entries(std::slice::from_ref(entry))?;
            events.push(AppEvent::EntryUpdated(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn state() -> AppState {
        AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap()
    }

    #[test]
    fn history_items_are_removed_and_cleared() {
        let mut state = state();
        state.store_anime(vec![Anime::new(AnimeId(1))]).unwrap();
        for episode in 1..=3 {
            let id = state
                .db
                .add_history(AnimeId(1), episode, Timestamp::UNIX_EPOCH)
                .unwrap();
            state.history.push(HistoryItem {
                previous: None,
                player: None,
                id,
                anime_id: AnimeId(1),
                episode,
                time: Timestamp::UNIX_EPOCH,
            });
        }
        let second = state.history[1].id;
        state.remove_history(second).unwrap();
        let episodes: Vec<u32> = state.stored().history.iter().map(|h| h.episode).collect();
        assert_eq!(episodes, [1, 3]);
        assert_eq!(state.history.len(), 2);
        state.clear_history().unwrap();
        assert!(state.history.is_empty());
        assert!(state.stored().history.is_empty());
    }

    #[test]
    fn edits_that_watch_more_episodes_are_added_to_history() {
        let mut state = state();
        state.store_anime(vec![Anime::new(AnimeId(1))]).unwrap();
        let mut entry = ListEntry::new(AnimeId(1));
        entry.status = shiori_core::ListStatus::Watching;
        entry.watched_episodes = 2;
        let events = state
            .edit_entry(entry.clone(), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert!(events.contains(&AppEvent::HistoryChanged));
        // Going back an episode is a correction, not watching.
        entry.watched_episodes = 1;
        let events = state
            .edit_entry(entry.clone(), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert!(!events.contains(&AppEvent::HistoryChanged));
        // Plain saves are imports and uploads.
        entry.watched_episodes = 5;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        let episodes: Vec<u32> = state.stored().history.iter().map(|h| h.episode).collect();
        assert_eq!(episodes, [2]);
        assert_eq!(state.history.len(), 1);
    }

    #[test]
    fn a_local_list_saves_and_removes_without_queuing() {
        let mut state = state();
        state.settings.list = Some(ListLocation::Local);
        state.store_anime(vec![Anime::new(AnimeId(1))]).unwrap();
        let mut entry = ListEntry::new(AnimeId(1));
        entry.watched_episodes = 2;
        let events = state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(events, [AppEvent::EntryUpdated(AnimeId(1))]);
        assert!(state.queue.is_empty());
        assert_eq!(state.stored().entries[&AnimeId(1)].watched_episodes, 2);

        let events = state
            .remove_entry(AnimeId(1), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert_eq!(events, [AppEvent::EntryDeleted(AnimeId(1))]);
        assert!(state.entries.is_empty());
        assert!(state.stored().entries.is_empty());
        assert!(state.stored().queue.is_empty());
    }

    #[test]
    fn restoring_a_backup_reloads_everything() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = state();
        let mut anime = Anime::new(AnimeId(1));
        anime.titles.romaji = "Sousou no Frieren".into();
        state.store_anime(vec![anime]).unwrap();
        let mut entry = ListEntry::new(AnimeId(1));
        entry.watched_episodes = 3;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        let backup = dir.path().join("backup.sqlite");
        state.back_up(&backup).unwrap();

        state
            .remove_entry(AnimeId(1), Timestamp::UNIX_EPOCH)
            .unwrap();
        state.store_anime(vec![Anime::new(AnimeId(2))]).unwrap();
        state.restore(&backup).unwrap();
        assert_eq!(state.entries[&AnimeId(1)].watched_episodes, 3);
        assert!(!state.anime.contains_key(&AnimeId(2)));
        // Recognition sees the restored titles.
        assert!(!state.title_index.lookup("sousou no frieren").is_empty());
    }

    #[test]
    fn clearing_the_queue_keeps_the_entry() {
        let mut state = state();
        state.store_anime(vec![Anime::new(AnimeId(1))]).unwrap();
        let mut entry = ListEntry::new(AnimeId(1));
        entry.watched_episodes = 2;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        assert!(state.queue.contains(AnimeId(1)));
        state.clear_queue().unwrap();
        assert!(state.queue.is_empty());
        assert!(state.stored().queue.is_empty());
        assert_eq!(state.entries[&AnimeId(1)].watched_episodes, 2);
    }

    #[test]
    fn anime_settings_update_recognition() {
        let mut state = state();
        let mut anime = Anime::new(AnimeId(1));
        anime.titles.romaji = "Sousou no Frieren".into();
        state.store_anime(vec![anime]).unwrap();
        let settings = AnimeSettings {
            id: AnimeId(1),
            display_title: "Frieren".into(),
            synonyms: vec!["Frieren Beyond".into()],
            ..AnimeSettings::default()
        };
        let events = state.save_anime_settings(settings.clone()).unwrap();
        assert_eq!(events, [AppEvent::AnimeSettingsUpdated(AnimeId(1))]);
        assert_eq!(state.title(AnimeId(1)), "Frieren");
        assert_eq!(state.title_index.lookup("Frieren Beyond")[0].0, AnimeId(1));
        assert_eq!(state.stored().anime_settings[&AnimeId(1)], settings);
        // Saving the same settings again changes nothing.
        assert!(state.save_anime_settings(settings).unwrap().is_empty());
    }

    #[test]
    fn numbering_is_validated_saved_and_forgotten() {
        use shiori_core::recognition::SequenceEntry;
        let mut state = state();
        let mut one = Anime::new(AnimeId(1));
        one.titles.romaji = "Show".into();
        one.episode_count = Some(12);
        let mut two = one.clone();
        two.id = AnimeId(2);
        two.titles.romaji = "Show 2".into();
        state.store_anime(vec![one, two]).unwrap();
        let mut sequence = NumberingSequence {
            id: 0,
            root: AnimeId(1),
            entries: vec![
                SequenceEntry {
                    anime: AnimeId(1),
                    first: 1,
                    last: 12,
                },
                SequenceEntry {
                    anime: AnimeId(2),
                    first: 12,
                    last: 23,
                },
            ],
            saved: Timestamp::UNIX_EPOCH,
        };
        let error = state.save_numbering(sequence.clone()).unwrap_err();
        assert_eq!(error.to_string(), "Show and Show 2 overlap.");
        assert!(state.numbering.sequences().is_empty());

        sequence.entries[1].first = 13;
        sequence.entries[1].last = 24;
        let (saved, events) = state.save_numbering(sequence).unwrap();
        assert_eq!(events, [AppEvent::NumberingChanged]);
        assert_eq!(state.numbering.of(AnimeId(2)).map(|s| s.id), Some(saved.id));
        assert_eq!(state.stored().numbering, std::slice::from_ref(&saved));

        state.forget_numbering(saved.id).unwrap();
        assert!(state.numbering.of(AnimeId(2)).is_none());
        assert!(state.stored().numbering.is_empty());
    }

    #[test]
    fn linking_a_title_moves_recognition_to_the_new_anime() {
        let mut state = state();
        let mut one = Anime::new(AnimeId(1));
        one.titles.romaji = "Kusuriya no Hitorigoto 2nd Season".into();
        let mut two = Anime::new(AnimeId(2));
        two.titles.romaji = "Kusuriya no Hitorigoto 3rd Season".into();
        state.store_anime(vec![one, two]).unwrap();
        let date = FuzzyDate::new(2026, 11, 14);

        state.link_title(AnimeId(1), "Kusuriya S3", date).unwrap();
        assert_eq!(state.title_index.lookup("Kusuriya S3")[0].0, AnimeId(1));

        let events = state.link_title(AnimeId(2), "Kusuriya S3", date).unwrap();
        assert_eq!(
            events,
            [
                AppEvent::AnimeSettingsUpdated(AnimeId(1)),
                AppEvent::AnimeSettingsUpdated(AnimeId(2))
            ]
        );
        assert_eq!(state.title_index.lookup("Kusuriya S3"), [(AnimeId(2), 2.0)]);
        let stored = state.stored().anime_settings;
        assert!(stored[&AnimeId(1)].synonyms.is_empty());
        assert_eq!(stored[&AnimeId(2)].linked[0].title, "Kusuriya S3");
    }
}
