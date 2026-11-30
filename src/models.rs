use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Ref<T> {
    Id(u64),
    Expanded(Box<T>),
}

impl<T> Ref<T> {
    pub fn expanded(&self) -> Option<&T> {
        match self {
            Self::Id(_) => None,
            Self::Expanded(value) => Some(value),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub id: u64,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kind {
    pub id: u64,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Image {
    pub id: u64,
    pub image_id: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub url: Option<String>,
    pub alpha_channel: Option<bool>,
    pub animated: Option<bool>,
    pub game: Option<Ref<Game>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: u64,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub summary: Option<String>,
    pub storyline: Option<String>,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    pub first_release_date: Option<DateTime<Utc>>,
    pub cover: Option<Ref<Image>>,
    #[serde(default)]
    pub artworks: Vec<Ref<Image>>,
    #[serde(default)]
    pub screenshots: Vec<Ref<Image>>,
    #[serde(default)]
    pub platforms: Vec<Ref<Platform>>,
    #[serde(default)]
    pub genres: Vec<Ref<Named>>,
    #[serde(default)]
    pub themes: Vec<Ref<Named>>,
    #[serde(default)]
    pub game_modes: Vec<Ref<Named>>,
    #[serde(default)]
    pub player_perspectives: Vec<Ref<Named>>,
    #[serde(default)]
    pub franchises: Vec<Ref<Named>>,
    #[serde(default)]
    pub collections: Vec<Ref<Named>>,
    #[serde(default)]
    pub keywords: Vec<Ref<Named>>,
    #[serde(default)]
    pub involved_companies: Vec<Ref<InvolvedCompany>>,
    #[serde(default)]
    pub release_dates: Vec<Ref<ReleaseDate>>,
    #[serde(default)]
    pub videos: Vec<Ref<GameVideo>>,
    #[serde(default)]
    pub websites: Vec<Ref<Website>>,
    #[serde(default)]
    pub alternative_names: Vec<Ref<AlternativeName>>,
    #[serde(default)]
    pub similar_games: Vec<Ref<Game>>,
    pub total_rating: Option<f64>,
    pub total_rating_count: Option<u64>,
    pub rating: Option<f64>,
    pub rating_count: Option<u64>,
    pub aggregated_rating: Option<f64>,
    pub aggregated_rating_count: Option<u64>,
    pub game_type: Option<Ref<Kind>>,
    pub parent_game: Option<Ref<Game>>,
    pub version_parent: Option<Ref<Game>>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    pub id: u64,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub abbreviation: Option<String>,
    pub alternative_name: Option<String>,
    pub generation: Option<u32>,
    pub summary: Option<String>,
    pub platform_logo: Option<Ref<Image>>,
    pub platform_family: Option<Ref<Named>>,
    pub platform_type: Option<Ref<Named>>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Company {
    pub id: u64,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub country: Option<u32>,
    pub logo: Option<Ref<Image>>,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    pub start_date: Option<DateTime<Utc>>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvolvedCompany {
    pub id: u64,
    pub company: Option<Ref<Company>>,
    pub game: Option<Ref<Game>>,
    #[serde(default)]
    pub developer: bool,
    #[serde(default)]
    pub publisher: bool,
    #[serde(default)]
    pub porting: bool,
    #[serde(default)]
    pub supporting: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReleaseRegion {
    pub id: u64,
    pub region: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReleaseDate {
    pub id: u64,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    pub date: Option<DateTime<Utc>>,
    pub human: Option<String>,
    pub y: Option<i32>,
    pub m: Option<u32>,
    pub d: Option<u32>,
    pub platform: Option<Ref<Platform>>,
    pub release_region: Option<Ref<ReleaseRegion>>,
    pub game: Option<Ref<Game>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GameVideo {
    pub id: u64,
    pub name: Option<String>,
    pub video_id: Option<String>,
    pub game: Option<Ref<Game>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Website {
    pub id: u64,
    pub url: Option<String>,
    pub trusted: Option<bool>,
    #[serde(rename = "type")]
    pub kind: Option<Ref<Kind>>,
    pub game: Option<Ref<Game>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AlternativeName {
    pub id: u64,
    pub name: Option<String>,
    pub comment: Option<String>,
    pub game: Option<Ref<Game>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: u64,
    pub name: Option<String>,
    pub alternative_name: Option<String>,
    pub description: Option<String>,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    pub published_at: Option<DateTime<Utc>>,
    pub game: Option<Ref<Game>>,
    pub platform: Option<Ref<Platform>>,
    pub character: Option<Ref<Named>>,
    pub collection: Option<Ref<Named>>,
    pub theme: Option<Ref<Named>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub count: u64,
}
