use std::marker::PhantomData;

use serde::de::DeserializeOwned;

use crate::{
    AlternativeName, Client, Company, Error, Game, GameVideo, Image, InvolvedCompany, Named,
    Platform, Query, ReleaseDate, SearchResult, Website, models::Count,
};

#[derive(Debug, Clone)]
pub struct Endpoint<'a, T> {
    client: &'a Client,
    path: String,
    item: PhantomData<fn() -> T>,
}

impl<T: DeserializeOwned> Endpoint<'_, T> {
    pub async fn query(&self, query: &Query) -> Result<Vec<T>, Error> {
        self.client.post(&self.path, query.to_string()).await
    }

    pub async fn count(&self, query: &Query) -> Result<u64, Error> {
        let count: Count = self
            .client
            .post(&format!("{}/count", self.path), query.count_body())
            .await?;
        Ok(count.count)
    }
}

impl Client {
    pub fn endpoint<T>(&self, path: impl Into<String>) -> Endpoint<'_, T> {
        Endpoint {
            client: self,
            path: path.into(),
            item: PhantomData,
        }
    }

    pub fn games(&self) -> Endpoint<'_, Game> {
        self.endpoint("games")
    }

    pub fn covers(&self) -> Endpoint<'_, Image> {
        self.endpoint("covers")
    }

    pub fn artworks(&self) -> Endpoint<'_, Image> {
        self.endpoint("artworks")
    }

    pub fn screenshots(&self) -> Endpoint<'_, Image> {
        self.endpoint("screenshots")
    }

    pub fn platforms(&self) -> Endpoint<'_, Platform> {
        self.endpoint("platforms")
    }

    pub fn platform_logos(&self) -> Endpoint<'_, Image> {
        self.endpoint("platform_logos")
    }

    pub fn genres(&self) -> Endpoint<'_, Named> {
        self.endpoint("genres")
    }

    pub fn themes(&self) -> Endpoint<'_, Named> {
        self.endpoint("themes")
    }

    pub fn game_modes(&self) -> Endpoint<'_, Named> {
        self.endpoint("game_modes")
    }

    pub fn player_perspectives(&self) -> Endpoint<'_, Named> {
        self.endpoint("player_perspectives")
    }

    pub fn franchises(&self) -> Endpoint<'_, Named> {
        self.endpoint("franchises")
    }

    pub fn collections(&self) -> Endpoint<'_, Named> {
        self.endpoint("collections")
    }

    pub fn keywords(&self) -> Endpoint<'_, Named> {
        self.endpoint("keywords")
    }

    pub fn companies(&self) -> Endpoint<'_, Company> {
        self.endpoint("companies")
    }

    pub fn involved_companies(&self) -> Endpoint<'_, InvolvedCompany> {
        self.endpoint("involved_companies")
    }

    pub fn release_dates(&self) -> Endpoint<'_, ReleaseDate> {
        self.endpoint("release_dates")
    }

    pub fn game_videos(&self) -> Endpoint<'_, GameVideo> {
        self.endpoint("game_videos")
    }

    pub fn websites(&self) -> Endpoint<'_, Website> {
        self.endpoint("websites")
    }

    pub fn alternative_names(&self) -> Endpoint<'_, AlternativeName> {
        self.endpoint("alternative_names")
    }

    pub fn search(&self) -> Endpoint<'_, SearchResult> {
        self.endpoint("search")
    }
}
