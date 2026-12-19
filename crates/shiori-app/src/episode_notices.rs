//! Which Watching anime got a new episode since Shiori last looked, for the
//! "new episode" desktop notification (decision I46).
//!
//! Airing data is refreshed only now and then, so an episode counts as
//! aired as soon as its `next_episode_time` has passed, even before the
//! refresh moves `last_aired_episode` on.

use crate::t;
use std::collections::BTreeMap;

use jiff::Timestamp;
use shiori_core::entry::is_in_list;
use shiori_core::{Anime, AnimeId, ListStatus};

use crate::state::AppState;

/// How many episodes of `anime` have aired by `now`.
pub fn aired_episodes(anime: &Anime, now: Timestamp) -> u32 {
    let next_has_aired = anime.next_episode_time.is_some_and(|time| time <= now);
    shiori_core::anime::aired_episodes(anime) + u32::from(next_has_aired)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub anime_id: AnimeId,
    /// The newest aired episode.
    pub episode: u32,
    /// Aired episodes not watched yet, this one included.
    pub behind: u32,
}

/// The Watching anime whose aired count went up since `seen`, and updates
/// `seen` to now.
///
/// An anime missing from `seen` only gets its count recorded: that is the
/// first look (the feature was just turned on, or the anime just moved to
/// Watching), and its older episodes are not news. Anime that left Watching
/// are forgotten, so coming back starts from a fresh first look. An episode
/// the user already watched, say on a stream, is not announced.
pub fn new_episode_notices(
    state: &AppState,
    now: Timestamp,
    seen: &mut BTreeMap<AnimeId, u32>,
) -> Vec<Notice> {
    let mut notices = Vec::new();
    let mut still_watching = BTreeMap::new();
    for entry in state.entries.values() {
        if !is_in_list(Some(entry)) || entry.status != ListStatus::Watching {
            continue;
        }
        let Some(anime) = state.anime.get(&entry.anime_id) else {
            continue;
        };
        let aired = aired_episodes(anime, now);
        if let Some(&before) = seen.get(&entry.anime_id)
            && aired > before
            && aired > entry.watched_episodes
        {
            notices.push(Notice {
                anime_id: entry.anime_id,
                episode: aired,
                behind: aired - entry.watched_episodes,
            });
        }
        still_watching.insert(entry.anime_id, aired);
    }
    *seen = still_watching;
    notices
}

/// The notification's title and text: one anime by name, several as a
/// count with their titles.
pub fn notification_text(state: &AppState, notices: &[Notice]) -> Option<(String, String)> {
    match notices {
        [] => None,
        [one] => {
            let title = state.title(one.anime_id);
            let body = if one.behind > 1 {
                t!("notice-catch-up", title = title, count = one.behind)
            } else {
                title
            };
            Some((t!("notice-episode-out", episode = one.episode), body))
        }
        many => {
            let titles: Vec<String> = many.iter().map(|n| state.title(n.anime_id)).collect();
            Some((
                t!("notice-new-episodes", count = many.len()),
                titles.join(", "),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use shiori_core::ListEntry;
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_second(seconds).unwrap()
    }

    /// Anime 1 has 6 aired and episode 7 at second 100; the user watched 5.
    fn state(status: ListStatus) -> AppState {
        let mut state = AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap();
        let mut anime = Anime::new(AnimeId(1));
        anime.titles.romaji = "Frieren".to_owned();
        anime.last_aired_episode = 6;
        anime.next_episode_time = Some(at(100));
        state.store_anime(vec![anime]).unwrap();
        let mut entry = ListEntry::new(AnimeId(1));
        entry.status = status;
        entry.watched_episodes = 5;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        state
    }

    #[test]
    fn the_next_episode_counts_once_its_time_has_passed() {
        let state = state(ListStatus::Watching);
        let anime = &state.anime[&AnimeId(1)];
        assert_eq!(aired_episodes(anime, at(99)), 6);
        assert_eq!(aired_episodes(anime, at(100)), 7);
    }

    #[test]
    fn the_first_look_is_quiet_and_a_new_episode_is_announced_once() {
        let state = state(ListStatus::Watching);
        let mut seen = BTreeMap::new();
        assert!(new_episode_notices(&state, at(50), &mut seen).is_empty());
        assert_eq!(seen[&AnimeId(1)], 6);

        let notices = new_episode_notices(&state, at(150), &mut seen);
        assert_eq!(
            notices,
            [Notice {
                anime_id: AnimeId(1),
                episode: 7,
                behind: 2
            }]
        );
        assert!(new_episode_notices(&state, at(200), &mut seen).is_empty());
        assert_eq!(
            notification_text(&state, &notices),
            Some((
                "Episode 7 is out".to_owned(),
                "Frieren · 2 episodes to catch up on".to_owned()
            ))
        );
    }

    #[test]
    fn episodes_already_watched_and_other_statuses_are_quiet() {
        let mut state = state(ListStatus::Watching);
        let mut seen = BTreeMap::from([(AnimeId(1), 6)]);
        let mut entry = state.entries[&AnimeId(1)].clone();
        entry.watched_episodes = 7;
        state.save_entry(entry, Timestamp::UNIX_EPOCH).unwrap();
        assert!(new_episode_notices(&state, at(150), &mut seen).is_empty());

        let state = self::state(ListStatus::PlanToWatch);
        let mut seen = BTreeMap::from([(AnimeId(1), 6)]);
        assert!(new_episode_notices(&state, at(150), &mut seen).is_empty());
        assert!(seen.is_empty(), "left Watching, so forgotten");
    }
}
