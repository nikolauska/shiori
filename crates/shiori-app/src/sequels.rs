//! "Up next" after finishing an anime: its sequel, when the user does not
//! have it in the list yet. Relations come from AniList (see
//! `Model::fetch_relations`), which also stores the related anime, so the
//! sequel can be added at once.

use shiori_core::anime::airing_status;
use shiori_core::entry::is_in_list;
use shiori_core::{AiringStatus, AnimeId, ListStatus, Relation, RelationKind};

use crate::state::AppState;

/// The sequel to offer: the earliest-starting sequel whose data is stored
/// and that is not in the list. A franchise can list several sequels (a TV
/// season and a movie); the first to air is the natural next watch.
pub fn sequel_to_offer(state: &AppState, relations: &[Relation]) -> Option<AnimeId> {
    relations
        .iter()
        .filter(|r| r.kind == RelationKind::Sequel)
        .filter(|r| !is_in_list(state.entries.get(&r.anime)))
        .filter_map(|r| state.anime.get(&r.anime))
        // An unknown start date sorts last rather than first.
        .min_by_key(|anime| (!anime.date_started.is_set(), anime.date_started))
        .map(|anime| anime.id)
}

/// The status to add a sequel with: something to watch now goes to
/// Watching, something still to come to Plan to watch.
pub fn status_for(state: &AppState, id: AnimeId, today_in_japan: jiff::civil::Date) -> ListStatus {
    match state
        .anime
        .get(&id)
        .map(|a| airing_status(a, today_in_japan))
    {
        Some(AiringStatus::Airing | AiringStatus::FinishedAiring) => ListStatus::Watching,
        _ => ListStatus::PlanToWatch,
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use shiori_core::{Anime, FuzzyDate, ListEntry};
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn state() -> AppState {
        let mut state = AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap();
        let anime = |id, year, status| {
            let mut a = Anime::new(AnimeId(id));
            a.date_started = FuzzyDate::new(year, 1, 1);
            a.status = status;
            a
        };
        state
            .store_anime(vec![
                anime(1, 2020, AiringStatus::FinishedAiring),
                anime(2, 2024, AiringStatus::FinishedAiring),
                anime(3, 2022, AiringStatus::FinishedAiring),
                anime(4, 2030, AiringStatus::NotYetAired),
            ])
            .unwrap();
        state
    }

    fn rel(kind: RelationKind, id: u32) -> Relation {
        Relation {
            kind,
            anime: AnimeId(id),
        }
    }

    #[test]
    fn the_earliest_sequel_not_in_the_list_is_offered() {
        let mut state = state();
        let relations = [
            rel(RelationKind::Prequel, 1),
            rel(RelationKind::Sequel, 2),
            rel(RelationKind::Sequel, 3),
            rel(RelationKind::Sequel, 9), // data not stored
        ];
        assert_eq!(sequel_to_offer(&state, &relations), Some(AnimeId(3)));

        let mut entry = ListEntry::new(AnimeId(3));
        entry.status = ListStatus::PlanToWatch;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(sequel_to_offer(&state, &relations), Some(AnimeId(2)));
        assert_eq!(
            sequel_to_offer(&state, &[rel(RelationKind::SideStory, 2)]),
            None
        );
    }

    #[test]
    fn aired_sequels_go_to_watching_and_coming_ones_to_plan_to_watch() {
        let state = state();
        let today = jiff::civil::date(2026, 12, 2);
        assert_eq!(status_for(&state, AnimeId(2), today), ListStatus::Watching);
        assert_eq!(
            status_for(&state, AnimeId(4), today),
            ListStatus::PlanToWatch
        );
    }
}
