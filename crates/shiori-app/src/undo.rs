//! Undo for list edits made in the app: a +1 on the wrong row, a status
//! click, a removal, or an update the tracker made for the wrong episode.
//!
//! Edits save as they are made (decision I22), so this is the only way back.
//! Each step remembers the entries as they were and puts them back through
//! the normal save path, which makes an undo just another queued change: the
//! queue keeps one item per anime with its changed fields combined, so an
//! undo before the next sync sends only the final state.
//!
//! The log lives in memory only. Imports, uploads and syncs bypass it on
//! purpose; they are not the user's own edits.

use crate::t;
use anyhow::Result;
use jiff::Timestamp;
use shiori_core::{AnimeId, ListEntry};

use crate::list_view::status_label;
use crate::state::{AppEvent, AppState};

/// Enough to walk back a short burst of edits, without keeping a stale past
/// that a sync may long since have overwritten.
pub const MAX_STEPS: usize = 20;

#[derive(Debug, Clone, PartialEq)]
struct Change {
    anime_id: AnimeId,
    /// The entry before the edit; `None` when the anime was not in the list.
    before: Option<ListEntry>,
    /// The history row the edit wrote. Left behind, it would count an
    /// episode the user takes back as watched.
    history_id: Option<i64>,
    after: Option<ListEntry>,
}

#[derive(Debug, Clone, PartialEq)]
struct Step {
    label: String,
    changes: Vec<Change>,
}

#[derive(Debug, Default)]
pub struct UndoLog {
    redo: Option<Redo>,
    steps: Vec<Step>,
    /// A group being collected: edits made until `finish` undo together.
    open: Option<Step>,
}

#[derive(Debug)]
struct Redo {
    label: String,
    restored: Option<ListEntry>,
    entry: ListEntry,
    player: Option<String>,
}

impl UndoLog {
    // A row must never undo a different edit, a group or a newer synced entry.
    pub fn history_undo(&self, state: &AppState) -> Option<i64> {
        let [change] = self.steps.last()?.changes.as_slice() else {
            return None;
        };
        let id = change.history_id?;
        let item = state.history.last()?;
        (self.open.is_none()
            && item.id == id
            && item.anime_id == change.anime_id
            && state.entries.get(&change.anime_id) == change.after.as_ref())
        .then_some(id)
    }

    pub fn redo_label(&self, state: &AppState) -> Option<&str> {
        let redo = self.redo.as_ref()?;
        (self.open.is_none()
            && state.anime.contains_key(&redo.entry.anime_id)
            && in_list(state, redo.entry.anime_id) == redo.restored)
            .then_some(redo.label.as_str())
    }

    pub fn redo_history(
        &mut self,
        state: &mut AppState,
        now: Timestamp,
    ) -> Result<(Vec<AppEvent>, Option<String>)> {
        if self.redo_label(state).is_none() {
            return Ok((Vec::new(), None));
        }
        let redo = self.redo.take().unwrap();
        self.edit_from(state, redo.entry, now, redo.player.as_deref())
    }

    /// Makes the edits from now until `finish` one step, so that a change
    /// to several anime at once is also taken back at once.
    pub fn begin(&mut self, label: impl Into<String>) {
        self.finish();
        self.open = Some(Step {
            label: label.into(),
            changes: Vec::new(),
        });
    }

    /// Closes the group and returns its label, if it changed anything.
    pub fn finish(&mut self) -> Option<String> {
        let step = self.open.take().filter(|s| !s.changes.is_empty())?;
        let label = step.label.clone();
        self.push(step);
        Some(label)
    }

    /// The step `undo` would take back.
    pub fn last_label(&self) -> Option<&str> {
        self.steps.last().map(|s| s.label.as_str())
    }

    /// Forgets everything, for when the list itself was swapped out and the
    /// old entries no longer belong to it.
    pub fn clear(&mut self) {
        self.redo = None;
        self.steps.clear();
        self.open = None;
    }

    /// Saves an edit the user made and remembers how to take it back.
    /// Returns the events and, outside a group, the step's label; an edit
    /// that changed nothing is not remembered.
    pub fn edit(
        &mut self,
        state: &mut AppState,
        entry: ListEntry,
        now: Timestamp,
    ) -> Result<(Vec<AppEvent>, Option<String>)> {
        self.edit_from(state, entry, now, None)
    }

    pub fn edit_from(
        &mut self,
        state: &mut AppState,
        entry: ListEntry,
        now: Timestamp,
        player: Option<&str>,
    ) -> Result<(Vec<AppEvent>, Option<String>)> {
        let id = entry.anime_id;
        let before = in_list(state, id);
        let history_len = state.history.len();
        let label = describe(&state.title(id), before.as_ref(), &entry);
        let events = state.edit_entry_from(entry, now, player)?;
        if events.is_empty() {
            return Ok((events, None));
        }
        let history_id = state.history.get(history_len).map(|h| h.id);
        let change = Change {
            anime_id: id,
            before,
            after: history_id.and_then(|_| in_list(state, id)),
            history_id,
        };
        Ok((events, self.record(change, label)))
    }

    /// Removes an entry and remembers it, so it can be added back.
    pub fn remove(
        &mut self,
        state: &mut AppState,
        id: AnimeId,
        now: Timestamp,
    ) -> Result<(Vec<AppEvent>, Option<String>)> {
        let Some(before) = in_list(state, id) else {
            return Ok((Vec::new(), None));
        };
        let label = t!("undo-removed", title = state.title(id));
        let events = state.remove_entry(id, now)?;
        let change = Change {
            anime_id: id,
            before: Some(before),
            after: None,
            history_id: None,
        };
        Ok((events, self.record(change, label)))
    }

    /// Takes back the newest step. Returns its label and the events, or
    /// `None` when there is nothing to undo.
    pub fn undo(
        &mut self,
        state: &mut AppState,
        now: Timestamp,
    ) -> Result<Option<(String, Vec<AppEvent>)>> {
        self.finish();
        let redo = self.history_undo(state).and_then(|_| {
            let item = state.history.last()?;
            Some((in_list(state, item.anime_id)?, item.player.clone()))
        });
        let Some(step) = self.steps.pop() else {
            return Ok(None);
        };
        self.redo = None;
        let mut events = Vec::new();
        // Newest first, so an anime edited twice in one group ends up as it
        // was before the first edit.
        for change in step.changes.into_iter().rev() {
            match change.before {
                // A plain save: putting the old count back is not watching.
                Some(entry) => events.extend(state.save_entry(entry, now)?),
                None => events.extend(state.remove_entry(change.anime_id, now)?),
            }
            if let Some(history_id) = change.history_id {
                events.extend(state.remove_history(history_id)?);
            }
        }
        if let Some((entry, player)) = redo {
            self.redo = Some(Redo {
                label: step.label.clone(),
                restored: in_list(state, entry.anime_id),
                entry,
                player,
            });
        }
        Ok(Some((step.label, events)))
    }

    fn record(&mut self, change: Change, label: String) -> Option<String> {
        self.redo = None;
        if let Some(open) = &mut self.open {
            open.changes.push(change);
            return None;
        }
        self.push(Step {
            label: label.clone(),
            changes: vec![change],
        });
        Some(label)
    }

    fn push(&mut self, step: Step) {
        self.steps.push(step);
        if self.steps.len() > MAX_STEPS {
            self.steps.remove(0);
        }
    }
}

/// The entry as the user knows it: one waiting to be deleted is already gone.
fn in_list(state: &AppState, id: AnimeId) -> Option<ListEntry> {
    state
        .entries
        .get(&id)
        .filter(|e| !e.pending_delete)
        .cloned()
}

/// What an edit did, in words for the status line next to Undo.
pub fn describe(title: &str, before: Option<&ListEntry>, after: &ListEntry) -> String {
    let Some(before) = before else {
        return t!(
            "undo-added",
            title = title,
            status = status_label(after.status)
        );
    };
    let (old, new) = (before.watched_episodes, after.watched_episodes);
    // Checked before the status: the tracker finishing a show changes both,
    // and the episode is what the user just watched.
    if new == old + 1 {
        return t!("undo-episode-watched", title = title, episode = new);
    }
    if after.status != before.status {
        return t!(
            "undo-moved",
            title = title,
            status = status_label(after.status)
        );
    }
    if new != old {
        return t!("undo-progress", title = title, count = new);
    }
    if after.score != before.score {
        return if after.score == 0 {
            t!("undo-score-cleared", title = title)
        } else {
            t!("undo-scored", title = title)
        };
    }
    if after.notes != before.notes {
        return t!("undo-notes", title = title);
    }
    if after.date_started != before.date_started || after.date_completed != before.date_completed {
        return t!("undo-dates", title = title);
    }
    t!("undo-changed", title = title)
}

#[cfg(test)]
mod tests {
    use shiori_core::{Anime, ListStatus};
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn state() -> AppState {
        let mut state = AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap();
        let named = |id, title: &str| {
            let mut anime = Anime::new(AnimeId(id));
            anime.titles.romaji = title.to_owned();
            anime
        };
        state
            .store_anime(vec![named(1, "One"), named(2, "Two")])
            .unwrap();
        state
    }

    fn watching(id: u32, watched: u32) -> ListEntry {
        let mut entry = ListEntry::new(AnimeId(id));
        entry.status = ListStatus::Watching;
        entry.watched_episodes = watched;
        entry
    }

    fn watched(state: &AppState, id: u32) -> Option<u32> {
        in_list(state, AnimeId(id)).map(|e| e.watched_episodes)
    }

    #[test]
    fn history_only_reverses_the_current_progress_edit() {
        let mut state = state();
        let mut log = UndoLog::default();
        let now = Timestamp::UNIX_EPOCH;
        state.save_entry(watching(1, 3), now).unwrap();
        log.edit_from(&mut state, watching(1, 5), now, Some("mpv"))
            .unwrap();
        let item = state.stored().history.pop().unwrap();
        assert_eq!(item.previous, Some(3));
        assert_eq!(item.player.as_deref(), Some("mpv"));
        assert_eq!(log.history_undo(&state), Some(item.id));
        log.undo(&mut state, now).unwrap();
        assert_eq!(watched(&state, 1), Some(3));
        log.redo_history(&mut state, now).unwrap();
        assert_eq!(watched(&state, 1), Some(5));
        assert_eq!(state.history.len(), 1);
        assert_eq!(state.history[0].player.as_deref(), Some("mpv"));
        log.edit(&mut state, watching(2, 0), now).unwrap();
        assert_eq!(log.history_undo(&state), None);
        assert!(log.redo_label(&state).is_none());
    }

    #[test]
    fn history_actions_do_not_replace_newer_synced_changes() {
        let mut state = state();
        let mut log = UndoLog::default();
        let now = Timestamp::UNIX_EPOCH;
        state.save_entry(watching(1, 3), now).unwrap();
        log.edit(&mut state, watching(1, 4), now).unwrap();
        state.save_entry(watching(1, 6), now).unwrap();
        assert_eq!(log.history_undo(&state), None);
        log.edit(&mut state, watching(1, 7), now).unwrap();
        log.undo(&mut state, now).unwrap();
        state.save_entry(watching(1, 8), now).unwrap();
        assert!(log.redo_label(&state).is_none());
        log.redo_history(&mut state, now).unwrap();
        assert_eq!(watched(&state, 1), Some(8));
    }

    #[test]
    fn an_episode_increase_and_its_history_row_are_taken_back() {
        let mut state = state();
        let mut log = UndoLog::default();
        state
            .save_entry(watching(1, 3), Timestamp::UNIX_EPOCH)
            .unwrap();
        let (_, label) = log
            .edit(&mut state, watching(1, 4), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert_eq!(label.as_deref(), Some("Marked episode 4 of One watched"));
        assert_eq!(state.history.len(), 1);

        let (label, _) = log
            .undo(&mut state, Timestamp::UNIX_EPOCH)
            .unwrap()
            .unwrap();
        assert_eq!(label, "Marked episode 4 of One watched");
        assert_eq!(watched(&state, 1), Some(3));
        assert!(state.history.is_empty());
        assert!(state.stored().history.is_empty());
        assert!(
            log.undo(&mut state, Timestamp::UNIX_EPOCH)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn an_added_anime_is_removed_and_a_removed_one_comes_back() {
        let mut state = state();
        let mut log = UndoLog::default();
        log.edit(&mut state, watching(1, 0), Timestamp::UNIX_EPOCH)
            .unwrap();
        log.undo(&mut state, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(watched(&state, 1), None);

        state
            .save_entry(watching(2, 5), Timestamp::UNIX_EPOCH)
            .unwrap();
        let (_, label) = log
            .remove(&mut state, AnimeId(2), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert_eq!(label.as_deref(), Some("Removed Two from the list"));
        assert_eq!(watched(&state, 2), None);
        log.undo(&mut state, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(watched(&state, 2), Some(5));
    }

    #[test]
    fn a_group_undoes_as_one_step() {
        let mut state = state();
        let mut log = UndoLog::default();
        state
            .save_entry(watching(1, 1), Timestamp::UNIX_EPOCH)
            .unwrap();
        state
            .save_entry(watching(2, 2), Timestamp::UNIX_EPOCH)
            .unwrap();
        log.begin("Moved 2 anime to Completed");
        for id in [1, 2] {
            let mut entry = in_list(&state, AnimeId(id)).unwrap();
            entry.status = ListStatus::Completed;
            let (_, label) = log.edit(&mut state, entry, Timestamp::UNIX_EPOCH).unwrap();
            assert_eq!(label, None, "a grouped edit has no label of its own");
        }
        assert_eq!(log.finish().as_deref(), Some("Moved 2 anime to Completed"));

        log.undo(&mut state, Timestamp::UNIX_EPOCH).unwrap();
        for id in [1, 2] {
            assert_eq!(state.entries[&AnimeId(id)].status, ListStatus::Watching);
        }
    }

    #[test]
    fn edits_that_change_nothing_are_not_remembered() {
        let mut state = state();
        let mut log = UndoLog::default();
        state
            .save_entry(watching(1, 1), Timestamp::UNIX_EPOCH)
            .unwrap();
        let (_, label) = log
            .edit(&mut state, watching(1, 1), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert_eq!(label, None);
        assert_eq!(log.last_label(), None);
        log.begin("Nothing");
        assert_eq!(log.finish(), None);
    }

    #[test]
    fn only_the_newest_steps_are_kept() {
        let mut state = state();
        let mut log = UndoLog::default();
        for n in 1..=(MAX_STEPS as u32 + 5) {
            log.edit(&mut state, watching(1, n), Timestamp::UNIX_EPOCH)
                .unwrap();
        }
        let mut undone = 0;
        while log
            .undo(&mut state, Timestamp::UNIX_EPOCH)
            .unwrap()
            .is_some()
        {
            undone += 1;
        }
        assert_eq!(undone, MAX_STEPS);
        assert_eq!(watched(&state, 1), Some(5));
    }

    #[test]
    fn descriptions_name_what_changed() {
        let before = watching(1, 6);
        let mut after = before.clone();
        after.watched_episodes = 7;
        after.status = ListStatus::Completed;
        assert_eq!(
            describe("X", Some(&before), &after),
            "Marked episode 7 of X watched"
        );
        after.watched_episodes = 6;
        assert_eq!(describe("X", Some(&before), &after), "Moved X to Completed");
        let mut after = before.clone();
        after.watched_episodes = 2;
        assert_eq!(
            describe("X", Some(&before), &after),
            "Set X to 2 watched episodes"
        );
        let mut after = before.clone();
        after.score = 80;
        assert_eq!(describe("X", Some(&before), &after), "Scored X");
        assert_eq!(describe("X", None, &before), "Added X to Watching");
        let mut after = before.clone();
        after.notes = "Good".to_owned();
        assert_eq!(
            describe("X", Some(&before), &after),
            "Edited the notes of X"
        );
        let mut after = before.clone();
        after.date_completed = shiori_core::FuzzyDate::new(2026, 12, 2);
        assert_eq!(
            describe("X", Some(&before), &after),
            "Changed the dates of X"
        );
    }
}
