//! Chart-only fields stay out of the stored anime and ordinary search requests.
use super::{
    AniList,
    json::{MediaJson, PageInfoJson, search_variables, to_anime},
};
use crate::ServiceError;
use serde::Deserialize;
use shiori_core::{Anime, AnimeId, SearchParams, Season, ServiceId};

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "Page")]
    page: Page,
}
#[derive(Deserialize)]
struct Page {
    #[serde(rename = "pageInfo")]
    info: PageInfoJson,
    media: Vec<Media>,
}
#[derive(Deserialize)]
struct Media {
    #[serde(flatten)]
    base: MediaJson,
    trending: Option<u32>,
    favourites: Option<u32>,
    relations: Relations,
}
#[derive(Deserialize)]
struct Relations {
    edges: Vec<Edge>,
}
#[derive(Deserialize)]
struct Edge {
    #[serde(rename = "relationType")]
    kind: String,
    node: Node,
}
#[derive(Deserialize)]
struct Node {
    id: AnimeId,
    #[serde(rename = "idMal")]
    mal: Option<AnimeId>,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Debug)]
pub struct SeasonItem {
    pub anime: Anime,
    pub anilist_id: AnimeId,
    pub trending: Option<u32>,
    pub favorites: Option<u32>,
    pub sequel: bool,
    pub prequels: Vec<AnimeId>,
}

impl Media {
    fn into_item(self, service: ServiceId) -> Option<SeasonItem> {
        let mut anime = to_anime(self.base, jiff::Timestamp::now())?;
        let anilist_id = anime.id;
        // List entries and their prequels must use the same id space.
        match service {
            ServiceId::AniList => {}
            ServiceId::MyAnimeList => anime.id = AnimeId(anime.mal_id?),
            ServiceId::Kitsu => return None,
        }
        let mut sequel = false;
        let prequels = self
            .relations
            .edges
            .into_iter()
            .filter(|e| e.kind == "PREQUEL" && e.node.kind == "ANIME")
            .filter_map(|e| {
                sequel = true;
                if service == ServiceId::MyAnimeList {
                    e.node.mal
                } else {
                    Some(e.node.id)
                }
            })
            .collect();
        Some(SeasonItem {
            anime,
            anilist_id,
            trending: self.trending,
            favorites: self.favourites,
            sequel,
            prequels,
        })
    }
}

impl AniList {
    pub async fn season(
        &self,
        season: Season,
        service: ServiceId,
    ) -> Result<Vec<SeasonItem>, ServiceError> {
        let params = SearchParams {
            year: Some(season.year),
            season: Some(season.name),
            ..Default::default()
        };
        let mut items = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut page = 1;
        loop {
            let data: Data = self
                .request(
                    include_str!("queries/season.graphql"),
                    search_variables(&params, page),
                    None,
                    "Could not load season.",
                    None,
                )
                .await?;
            items.extend(
                data.page
                    .media
                    .into_iter()
                    .filter_map(|m| m.into_item(service))
                    .filter(|item| seen.insert(item.anime.id)),
            );
            if !data.page.info.has_next_page {
                return Ok(items);
            }
            page += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_maps_both_ends_of_a_sequel_and_keeps_airing_time() {
        let media:Media=serde_json::from_str(r#"{"id":12,"idMal":80,"nextAiringEpisode":{"episode":1,"airingAt":1800000000},"relations":{"edges":[{"relationType":"PREQUEL","node":{"id":10,"idMal":70,"type":"ANIME"}}]}}"#).unwrap();
        let item = media.into_item(ServiceId::MyAnimeList).unwrap();
        assert_eq!(item.anime.id, AnimeId(80));
        assert_eq!(item.prequels, [AnimeId(70)]);
        assert_eq!(
            item.anime.next_episode_time.unwrap().as_second(),
            1800000000
        );
    }
}
