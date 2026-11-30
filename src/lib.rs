#![doc = include_str!("../README.md")]

mod client;
mod endpoint;
mod error;
mod image;
mod models;
mod query;

pub use client::Client;
pub use endpoint::Endpoint;
pub use error::Error;
pub use image::{ImageSize, image_url, image_url_2x};
pub use models::{
    AlternativeName, Company, Game, GameVideo, Image, InvolvedCompany, Kind, Named, Platform, Ref,
    ReleaseDate, ReleaseRegion, SearchResult, Website,
};
pub use query::{Order, Query, list, quote};
