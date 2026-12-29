//! How values are written in the UI: labels, dates and counts that several
//! views share, in the active language (see `shiori_app::i18n`).

use shiori_app::t;
use shiori_core::ServiceId;
use shiori_core::anime::airing_status;
use shiori_core::date::Season;
use shiori_core::{AiringStatus, Anime, AnimeType, FuzzyDate, ListEntry, SeasonName};
use shiori_sync::anilist::score::{self, ScoreFormat};
use shiori_sync::score::Rating;

use shiori_app::list_view::ListColumn;
use shiori_app::state::AppState;

pub use shiori_app::list_view::status_label;

pub fn type_label(kind: AnimeType) -> String {
    match kind {
        AnimeType::Unknown => String::new(),
        AnimeType::Tv => t!("type-tv"),
        AnimeType::Ova => t!("type-ova"),
        AnimeType::Movie => t!("type-movie"),
        AnimeType::Special => t!("type-special"),
        AnimeType::Ona => t!("type-ona"),
        AnimeType::Music => t!("type-music"),
    }
}

/// A month's short name, 1 to 12.
pub fn month_short(month: i8) -> String {
    t!("month-short", month = month)
}

/// A date as day and month, "3 Dec" or "3.12.".
pub fn day_month(date: jiff::civil::Date) -> String {
    t!(
        "day-month",
        day = date.day(),
        month = month_short(date.month()),
        number = date.month()
    )
}

/// "Wednesday, 2 December" or "Keskiviikko 2.12.".
pub fn long_date(date: jiff::civil::Date) -> String {
    t!(
        "long-date",
        weekday = weekday(date),
        day = date.day(),
        month = date.month()
    )
}

pub fn weekday(date: jiff::civil::Date) -> String {
    t!("weekday", day = date.weekday().to_monday_one_offset())
}

pub fn relation_label(kind: shiori_core::RelationKind) -> String {
    use shiori_core::RelationKind as K;
    let key = match kind {
        K::Prequel => "prequel",
        K::Sequel => "sequel",
        K::SideStory => "side-story",
        K::Alternative => "alternative",
        K::SpinOff => "spin-off",
        K::Summary => "summary",
        K::Parent => "parent",
        K::Other => "other",
    };
    t!("relation", kind = key)
}

/// "1 episode", "3 episodes".
pub fn episodes(count: u32) -> String {
    t!("episode-count", count = count)
}

/// An episode length or other span in minutes, "24 min".
pub fn minutes(m: u32) -> String {
    t!("minutes", minutes = m)
}

/// Today's date in Japan, where airing dates are given. Japan has no
/// daylight saving time, so a fixed offset is exact and needs no time zone
/// database.
pub fn today_in_japan() -> jiff::civil::Date {
    jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::fixed(jiff::tz::offset(9)))
        .date()
}

pub fn airing_label(anime: &Anime, today_in_japan: jiff::civil::Date) -> String {
    match airing_status(anime, today_in_japan) {
        AiringStatus::FinishedAiring => t!("airing-finished"),
        AiringStatus::Airing => t!("airing-current"),
        AiringStatus::NotYetAired => t!("airing-not-yet"),
        AiringStatus::Unknown => String::new(),
    }
}

/// The start of a text, for showing folded: the first paragraph, cut at a
/// word near `limit` characters with "…" when it is longer.
pub fn opening(text: &str, limit: usize) -> String {
    let first = text
        .trim()
        .split("\n")
        .find(|p| !p.trim().is_empty())
        .unwrap_or("")
        .trim();
    if first.chars().count() <= limit {
        return first.to_owned();
    }
    let cut: String = first.chars().take(limit).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}…", cut.trim_end_matches([',', ';', ':', ' ']))
}

/// A synopsis as plain text. Services send some HTML: line breaks become
/// new lines, other tags are dropped, and the common entities are decoded.
pub fn plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            // A lone "<" is text, not a tag.
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let tag = rest[start + 1..start + end].trim().to_ascii_lowercase();
        if tag.starts_with("br") || tag == "/p" {
            out.push('\n');
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    let out = out
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&amp;", "&");
    // AniList often sends "<br>\n", which would leave blank lines doubled.
    let mut text = String::with_capacity(out.len());
    let mut newlines = 0;
    for c in out.trim().chars() {
        if c == '\n' {
            newlines += 1;
            if newlines > 2 {
                continue;
            }
        } else {
            newlines = 0;
        }
        text.push(c);
    }
    text
}

pub fn season_label(date: FuzzyDate) -> String {
    season_name(Season::from_date(date))
}

pub fn season_name(season: Season) -> String {
    if !season.is_valid() {
        return String::new();
    }
    let name = match season.name {
        SeasonName::Winter => "winter",
        SeasonName::Spring => "spring",
        SeasonName::Summer => "summer",
        SeasonName::Fall => "fall",
        SeasonName::Unknown => return String::new(),
    };
    t!("season", season = name, year = season.year.to_string())
}

pub fn date_label(date: FuzzyDate) -> String {
    if date.is_empty() {
        String::new()
    } else {
        date.to_string()
    }
}

/// Which stars or menu the score control shows. MyAnimeList scores whole
/// numbers 1 to 10, the same steps as AniList's `POINT_10`.
pub fn score_format(state: &AppState) -> ScoreFormat {
    if state.catalog_service() == ServiceId::MyAnimeList {
        return ScoreFormat::Point10;
    }
    ScoreFormat::from_name(&state.accounts.anilist.rating_system)
}

/// The choices in the score menu, with the service's own labels.
pub fn ratings(state: &AppState) -> Vec<Rating> {
    if state.catalog_service() == ServiceId::MyAnimeList {
        return shiori_sync::myanimelist::score::rating_list();
    }
    score::rating_list(score_format(state))
}

pub fn score_label(state: &AppState, score: u8) -> String {
    if score == 0 {
        String::new()
    } else {
        shiori_app::service::format_rating(state, score)
    }
}

pub fn progress_label(entry: &ListEntry, anime: Option<&Anime>) -> String {
    let total = anime
        .and_then(|a| a.episode_count)
        .map_or("?".to_owned(), |c| c.to_string());
    format!("{}/{total}", entry.watched_episodes)
}

/// The text of one cell in the anime list.
pub fn cell(
    state: &AppState,
    column: ListColumn,
    anime: &Anime,
    entry: Option<&ListEntry>,
) -> String {
    match column {
        ListColumn::Title => state.title(anime.id),
        ListColumn::Progress => entry
            .map(|e| progress_label(e, Some(anime)))
            .unwrap_or_default(),
        ListColumn::Duration => anime.episode_length.map(minutes).unwrap_or_default(),
        ListColumn::Rewatches => entry
            .filter(|e| e.rewatched_times > 0)
            .map(|e| e.rewatched_times.to_string())
            .unwrap_or_default(),
        ListColumn::Score => entry
            .map(|e| score_label(state, e.score))
            .unwrap_or_default(),
        ListColumn::Average => {
            if anime.score > 0.0 {
                shiori_app::i18n::decimal(f64::from(anime.score), 2)
            } else {
                String::new()
            }
        }
        ListColumn::Type => type_label(anime.kind),
        ListColumn::Season => season_label(anime.date_started),
        ListColumn::Started => entry
            .map(|e| date_label(e.date_started))
            .unwrap_or_default(),
        ListColumn::Completed => entry
            .map(|e| date_label(e.date_completed))
            .unwrap_or_default(),
        ListColumn::LastUpdated => entry
            .filter(|e| e.last_updated.as_second() > 0)
            .map(|e| e.last_updated.strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default(),
        ListColumn::Notes => entry.map(|e| e.notes.clone()).unwrap_or_default(),
        // Sorts only; the table never shows them as columns.
        ListColumn::NewEpisodes | ListColumn::NextAiring => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synopsis_html_becomes_text() {
        let html = "A <i>story</i> of &quot;Tom &amp; Jerry&quot;.<br>\n<br>\n(Source: AniList)";
        assert_eq!(
            plain_text(html),
            "A story of \"Tom & Jerry\".\n\n(Source: AniList)"
        );
        assert_eq!(plain_text("1 < 2"), "1 < 2");
    }

    #[test]
    fn opening_keeps_the_first_paragraph_and_cuts_at_a_word() {
        assert_eq!(opening("\nShort one.\n\nSecond.", 50), "Short one.");
        assert_eq!(opening("one two three four", 12), "one two…");
    }
}
