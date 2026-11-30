use chrono::{TimeZone, Utc};
use igdb_rs::{Game, Query, Ref};
use serde_json::json;
use wiremock::{Mock, ResponseTemplate, matchers::path};

use crate::common::mock_client;

#[tokio::test]
async fn references_are_ids_or_expanded_values() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": 1, "cover": 94882, "platforms": [19, { "id": 4, "name": "Nintendo 64" }] }
        ])))
        .mount(&server)
        .await;

    let games = client.games().query(&Query::new()).await.unwrap();
    let game = &games[0];

    assert_eq!(game.cover, Some(Ref::Id(94882)));
    assert_eq!(game.cover.as_ref().unwrap().expanded(), None);
    assert_eq!(game.platforms[0].expanded(), None);
    assert_eq!(
        game.platforms[1].expanded().unwrap().name.as_deref(),
        Some("Nintendo 64")
    );
}

#[tokio::test]
async fn timestamps_are_unix_seconds() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": 1, "first_release_date": 816912000 },
            { "id": 2, "first_release_date": null },
            { "id": 3 }
        ])))
        .mount(&server)
        .await;

    let games: Vec<Game> = client.games().query(&Query::new()).await.unwrap();
    let dates: Vec<_> = games.iter().map(|game| game.first_release_date).collect();

    assert_eq!(
        dates,
        vec![
            Utc.with_ymd_and_hms(1995, 11, 21, 0, 0, 0).single(),
            None,
            None
        ]
    );
}
