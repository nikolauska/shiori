//! Finding anime in the list for the command palette (Ctrl+K).
//!
//! Matching is the list filter's, so a title found by one is found by the
//! other. The palette shows only a handful of rows, so the order matters
//! more than in the list: what the user is most likely reaching for comes
//! first.

use shiori_core::entry::is_in_list;
use shiori_core::{AnimeId, ListStatus};

use crate::list_view::matches_filter;
use crate::state::AppState;

/// The anime in the list whose titles contain `query`, best first: exact titles, those
/// that start with it, then what is being watched, then by title. Nothing
/// for an empty query, which would only list the whole list.
pub fn list_matches(state: &AppState, query: &str, limit: usize) -> Vec<AnimeId> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<_> = state
        .entries
        .values()
        .filter(|entry| is_in_list(Some(entry)))
        .filter_map(|entry| {
            let anime = state.anime.get(&entry.anime_id)?;
            let title = state.title(entry.anime_id).to_lowercase();
            (title.contains(&query) || matches_filter(anime, &query)).then(|| {
                (
                    title != query,
                    !title.starts_with(&query),
                    entry.status != ListStatus::Watching,
                    title,
                    entry.anime_id,
                )
            })
        })
        .collect();
    found.sort();
    found.into_iter().take(limit).map(|(.., id)| id).collect()
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use shiori_core::{Anime, ListEntry};
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn state(items: &[(u32, &str, ListStatus)]) -> AppState {
        let mut state = AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap();
        for &(id, title, status) in items {
            let mut anime = Anime::new(AnimeId(id));
            anime.titles.romaji = title.to_owned();
            state.store_anime(vec![anime]).unwrap();
            let mut entry = ListEntry::new(AnimeId(id));
            entry.status = status;
            state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        }
        state
    }

    fn ids(found: Vec<AnimeId>) -> Vec<u32> {
        found.into_iter().map(|id| id.0).collect()
    }

    #[test]
    fn titles_starting_with_the_text_and_watching_come_first() {
        let exact = state(&[
            (1, "Blue Box 2", ListStatus::Watching),
            (2, "Blue Box", ListStatus::Completed),
        ]);
        assert_eq!(ids(list_matches(&exact, "blue box", 1)), [2]);
        let state = state(&[
            (1, "Kusuriya no Hitorigoto", ListStatus::Completed),
            (2, "The Apothecary Diaries", ListStatus::Completed),
            (3, "Apothecary Diaries Season 3", ListStatus::Completed),
            (4, "Apothecary Diaries Season 2", ListStatus::Watching),
        ]);
        assert_eq!(ids(list_matches(&state, "apoth", 10)), [4, 3, 2]);
        assert_eq!(ids(list_matches(&state, "apoth", 2)), [4, 3]);
    }

    #[test]
    fn empty_text_and_anime_outside_the_list_find_nothing() {
        let mut state = state(&[(1, "Frieren", ListStatus::Watching)]);
        assert!(list_matches(&state, "  ", 10).is_empty());
        state
            .remove_entry(AnimeId(1), Timestamp::UNIX_EPOCH)
            .unwrap();
        assert!(list_matches(&state, "frie", 10).is_empty());
    }
}
