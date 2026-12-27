//! Numbers for the Statistics page.
//!
//! Two sources with different reach: the list covers all time (what is
//! completed, episode counts, scores), while watch history only goes back to
//! when Shiori started recording it, so the monthly activity starts there.

use std::collections::BTreeMap;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use shiori_core::entry::is_in_list;
use shiori_core::{ListEntry, ListStatus};

use crate::state::AppState;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stats {
    /// Anime per status, in `ListStatus::SHOWN` order.
    pub by_status: Vec<(ListStatus, usize)>,
    /// Episodes watched, rewatches included.
    pub episodes: u64,
    /// Minutes those episodes take, for anime whose episode length is known.
    pub minutes: u64,
    /// Mean of the scores given, 0 to 10; `None` when nothing is scored.
    pub mean_score: Option<f32>,
    /// How many anime got each score, 1 to 10 (index 0 is 1).
    pub scores: [usize; 10],
    /// Most frequent genres and studios among anime watched at least in
    /// part, most first, then by name.
    pub genres: Vec<(String, usize)>,
    pub studios: Vec<(String, usize)>,
    /// Episodes per (year, month) in local time, oldest first, every month
    /// from the first history row to `now` included, empty ones as 0.
    pub months: Vec<((i16, i8), usize)>,
}

/// How many genres and studios to list.
const TOP: usize = 8;

pub fn compute(state: &AppState, now: Timestamp, tz: &TimeZone) -> Stats {
    let entries: Vec<&ListEntry> = state
        .entries
        .values()
        .filter(|e| is_in_list(Some(e)))
        .collect();

    let by_status = ListStatus::SHOWN
        .iter()
        .map(|&status| {
            (
                status,
                entries.iter().filter(|e| e.status == status).count(),
            )
        })
        .collect();

    let mut episodes = 0u64;
    let mut minutes = 0u64;
    let mut scores = [0usize; 10];
    let mut score_sum = 0u64;
    let mut scored = 0u64;
    let mut genres: BTreeMap<&str, usize> = BTreeMap::new();
    let mut studios: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &entries {
        let anime = state.anime.get(&entry.anime_id);
        let count = anime.and_then(|a| a.episode_count).unwrap_or(0);
        // A rewatch counts the whole show again; without a known count there
        // is nothing to add.
        let watched =
            u64::from(entry.watched_episodes) + u64::from(entry.rewatched_times) * u64::from(count);
        episodes += watched;
        if let Some(length) = anime.and_then(|a| a.episode_length) {
            minutes += watched * u64::from(length);
        }
        if entry.score > 0 {
            // Rounded to the nearest of 1 to 10, so 85 on a 100-point scale
            // lands on 9 rather than 8.
            let bucket = ((usize::from(entry.score) + 5) / 10).clamp(1, 10);
            scores[bucket - 1] += 1;
            score_sum += u64::from(entry.score);
            scored += 1;
        }
        // Plan to watch says nothing about taste yet.
        if entry.watched_episodes > 0
            && let Some(anime) = anime
        {
            for genre in &anime.genres {
                *genres.entry(genre).or_default() += 1;
            }
            for studio in &anime.studios {
                *studios.entry(studio).or_default() += 1;
            }
        }
    }

    Stats {
        by_status,
        episodes,
        minutes,
        mean_score: if scored == 0 {
            None
        } else {
            Some(score_sum as f32 / scored as f32 / 10.0)
        },
        scores,
        genres: top(genres),
        studios: top(studios),
        months: months(state, now, tz),
    }
}

fn top(counts: BTreeMap<&str, usize>) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts
        .into_iter()
        .map(|(name, n)| (name.to_owned(), n))
        .collect();
    // Stable sort over the map's name order keeps ties alphabetical.
    list.sort_by_key(|item| std::cmp::Reverse(item.1));
    list.truncate(TOP);
    list
}

fn months(state: &AppState, now: Timestamp, tz: &TimeZone) -> Vec<((i16, i8), usize)> {
    let month_of = |time: Timestamp| {
        let date = time.to_zoned_datetime(tz.clone()).date();
        (date.year(), date.month())
    };
    let mut counts: BTreeMap<(i16, i8), usize> = BTreeMap::new();
    for item in &state.history {
        *counts.entry(month_of(item.time)).or_default() += 1;
    }
    let Some(&first) = counts.keys().next() else {
        return Vec::new();
    };
    // Months without history are shown as zero, not skipped, so the bars
    // keep an even time scale.
    let last = month_of(now).max(*counts.keys().last().unwrap_or(&first));
    let mut out = Vec::new();
    let mut month = first;
    while month <= last {
        out.push((month, counts.get(&month).copied().unwrap_or(0)));
        month = if month.1 == 12 {
            (month.0 + 1, 1)
        } else {
            (month.0, month.1 + 1)
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use shiori_core::{Anime, AnimeId, HistoryItem};
    use shiori_store::{Accounts, Database, Settings};

    use super::*;

    fn at(date: &str) -> Timestamp {
        format!("{date}T12:00:00Z").parse().unwrap()
    }

    fn state() -> AppState {
        let mut state = AppState::new(
            Database::open_in_memory().unwrap(),
            Settings::default(),
            Accounts::default(),
        )
        .unwrap();
        let anime = |id, count, genres: &[&str]| {
            let mut a = Anime::new(AnimeId(id));
            a.episode_count = Some(count);
            a.episode_length = Some(24);
            a.genres = genres.iter().map(|g| g.to_string()).collect();
            a.studios = vec!["MAPPA".to_owned()];
            a
        };
        state
            .store_anime(vec![
                anime(1, 12, &["Action", "Drama"]),
                anime(2, 24, &["Action"]),
                anime(3, 12, &["Romance"]),
            ])
            .unwrap();
        let entry = |id, status, watched, score, rewatched| {
            let mut e = ListEntry::new(AnimeId(id));
            e.status = status;
            e.watched_episodes = watched;
            e.score = score;
            e.rewatched_times = rewatched;
            e
        };
        for e in [
            entry(1, ListStatus::Completed, 12, 85, 1),
            entry(2, ListStatus::Watching, 6, 70, 0),
            entry(3, ListStatus::PlanToWatch, 0, 0, 0),
        ] {
            state.save_entry(e, Timestamp::UNIX_EPOCH).unwrap();
        }
        state
    }

    #[test]
    fn list_totals_count_rewatches_and_skip_unscored() {
        let stats = compute(&state(), at("2026-12-02"), &TimeZone::UTC);
        assert_eq!(stats.episodes, 12 + 12 + 6);
        assert_eq!(stats.minutes, 30 * 24);
        assert_eq!(stats.mean_score, Some(7.75));
        assert_eq!(stats.scores[8], 1, "85 rounds to 9");
        assert_eq!(stats.scores[6], 1);
        assert_eq!(
            stats.genres,
            [("Action".to_owned(), 2), ("Drama".to_owned(), 1)]
        );
        assert_eq!(stats.studios, [("MAPPA".to_owned(), 2)]);
        let completed = stats
            .by_status
            .iter()
            .find(|(s, _)| *s == ListStatus::Completed);
        assert_eq!(completed, Some(&(ListStatus::Completed, 1)));
    }

    #[test]
    fn months_run_from_the_first_history_row_to_now_with_gaps_as_zero() {
        let mut state = state();
        for (episode, date) in [(1, "2026-10-03"), (2, "2026-10-20"), (3, "2026-12-01")] {
            state.history.push(HistoryItem {
                previous: None,
                player: None,
                id: episode,
                anime_id: AnimeId(2),
                episode: episode as u32,
                time: at(date),
            });
        }
        let stats = compute(&state, at("2027-01-05"), &TimeZone::UTC);
        assert_eq!(
            stats.months,
            [
                ((2026, 10), 2),
                ((2026, 11), 0),
                ((2026, 12), 1),
                ((2027, 1), 0)
            ]
        );
        assert!(
            compute(&self::state(), at("2026-12-02"), &TimeZone::UTC)
                .months
                .is_empty()
        );
    }
}
