use std::{error::Error as _, time::Duration};

use igdb_rs::{Client, Error, Order, Query};
use serde_json::json;
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{body_string, body_string_contains, header, method, path},
};

use crate::common::{bare_client, mock_client, token};

fn ok() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!([{ "id": 1, "name": "n" }]))
}

#[tokio::test]
async fn requests_a_token_with_the_credentials_in_the_body() {
    let (server, client) = bare_client().await;
    Mock::given(method("POST"))
        .and(path("/oauth2/token"))
        .and(body_string_contains("client_id=id"))
        .and(body_string_contains("client_secret=secret"))
        .and(body_string_contains("grant_type=client_credentials"))
        .respond_with(token("token-1", 5_000_000))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/v4/games"))
        .and(header("client-id", "id"))
        .and(header("authorization", "Bearer token-1"))
        .and(header("accept", "application/json"))
        .and(body_string("fields name;limit 1;"))
        .respond_with(ok())
        .expect(2)
        .mount(&server)
        .await;

    let query = Query::new().fields(["name"]).limit(1);
    client.games().query(&query).await.unwrap();
    client.games().query(&query).await.unwrap();
}

#[tokio::test]
async fn renews_an_expired_token() {
    let (server, client) = bare_client().await;
    Mock::given(path("/oauth2/token"))
        .respond_with(token("short", 30))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(path("/v4/games"))
        .respond_with(ok())
        .mount(&server)
        .await;

    client.games().query(&Query::new()).await.unwrap();
    client.games().query(&Query::new()).await.unwrap();
}

#[tokio::test]
async fn renews_a_rejected_token_once() {
    let (server, client) = bare_client().await;
    Mock::given(path("/oauth2/token"))
        .respond_with(token("stale", 5_000_000))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path("/oauth2/token"))
        .respond_with(token("fresh", 5_000_000))
        .mount(&server)
        .await;
    Mock::given(path("/v4/games"))
        .and(header("authorization", "Bearer stale"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "message": "expired" })))
        .mount(&server)
        .await;
    Mock::given(path("/v4/games"))
        .and(header("authorization", "Bearer fresh"))
        .respond_with(ok())
        .expect(2)
        .mount(&server)
        .await;

    client.games().query(&Query::new()).await.unwrap();
    client.games().query(&Query::new()).await.unwrap();
}

#[tokio::test]
async fn auth_failure_after_renewal_is_an_api_error() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "message": "Authorization Failure. Have you tried:",
            "Tip 1": "Ensure you are sending Authorization and Client-ID as headers."
        })))
        .expect(2)
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(
        error,
        Error::Api { status: 401, ref message } if message == "Authorization Failure. Have you tried:"
    ));
}

#[tokio::test]
async fn refused_credentials_are_an_auth_error() {
    let (server, client) = bare_client().await;
    Mock::given(path("/oauth2/token"))
        .respond_with(
            ResponseTemplate::new(403)
                .set_body_json(json!({ "status": 403, "message": "invalid client secret" })),
        )
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(
        error,
        Error::Auth { status: 403, ref message } if message == "invalid client secret"
    ));
    assert_eq!(
        error.to_string(),
        "Twitch authentication returned 403: invalid client secret"
    );
    assert!(error.source().is_none());
}

#[tokio::test]
async fn unexpected_token_body_is_a_decode_error() {
    let (server, client) = bare_client().await;
    Mock::given(path("/oauth2/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "token": "x" })))
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(error, Error::Decode(_)));
}

#[tokio::test]
async fn count_sends_only_the_search_and_the_filter() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games/count"))
        .and(body_string("search \"mario\";where platforms = (19);"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "count": 2001 })))
        .expect(1)
        .mount(&server)
        .await;

    let query = Query::new()
        .fields(["name"])
        .search("mario")
        .filter("platforms = (19)")
        .sort("name", Order::Asc)
        .limit(10);
    let count = client.games().count(&query).await.unwrap();

    assert_eq!(count, 2001);
}

#[tokio::test]
async fn syntax_errors_carry_their_titles_and_causes() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!([
            { "title": "Syntax Error", "status": 400 },
            { "title": "Invalid Field", "status": 400, "cause": "nope" },
            { "status": 400, "cause": "only a cause" },
            { "status": 400 }
        ])))
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(
        error,
        Error::Api { status: 400, ref message }
            if message == "Syntax Error, Invalid Field: nope, only a cause, "
    ));
    assert_eq!(
        error.to_string(),
        "IGDB returned 400: Syntax Error, Invalid Field: nope, only a cause, "
    );
}

#[tokio::test]
async fn errors_without_json_have_an_empty_message() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(503).set_body_string("Service Unavailable"))
        .mount(&server)
        .await;
    Mock::given(path("/v4/genres"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({})))
        .mount(&server)
        .await;

    let text = client.games().query(&Query::new()).await.unwrap_err();
    let empty = client.genres().query(&Query::new()).await.unwrap_err();

    assert!(matches!(text, Error::Api { status: 503, ref message } if message.is_empty()));
    assert!(matches!(empty, Error::Api { status: 500, ref message } if message.is_empty()));
}

#[tokio::test]
async fn missing_id_is_a_decode_error() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "name": "No id" }])))
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(error, Error::Decode(_)));
    assert!(
        error
            .to_string()
            .starts_with("IGDB response could not be decoded: ")
    );
    assert!(error.source().is_some());
}

#[tokio::test]
async fn rate_limit_carries_retry_after() {
    let (server, client) = mock_client().await;
    Mock::given(path("/v4/games"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "1"))
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(
        error,
        Error::RateLimited { retry_after: Some(delay) } if delay == Duration::from_secs(1)
    ));
    assert_eq!(error.to_string(), "IGDB rate limit reached");
}

#[tokio::test]
async fn slow_response_is_a_timeout() {
    let (server, client) = mock_client().await;
    let client = client.timeout(Duration::from_millis(50));
    Mock::given(path("/v4/games"))
        .respond_with(ok().set_delay(Duration::from_millis(500)))
        .mount(&server)
        .await;

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(error, Error::Timeout));
    assert_eq!(error.to_string(), "IGDB request timed out");
}

#[tokio::test]
async fn sends_every_request_with_the_given_http_client() {
    let (server, client) = bare_client().await;
    let http = reqwest::Client::builder()
        .user_agent("custom")
        .build()
        .unwrap();
    let client = client.http_client(http);
    Mock::given(path("/oauth2/token"))
        .and(header("user-agent", "custom"))
        .respond_with(token("token", 5_000_000))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/v4/games"))
        .and(header("user-agent", "custom"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;

    client.games().query(&Query::new()).await.unwrap();
}

#[tokio::test]
async fn unreachable_server_is_a_network_error_without_the_secret() {
    let client = Client::with_base_urls(
        "id",
        "secret-value",
        "http://127.0.0.1:9/v4",
        "http://127.0.0.1:9/oauth2/token?client_secret=secret-value",
    );

    let error = client.games().query(&Query::new()).await.unwrap_err();

    assert!(matches!(error, Error::Network(_)));
    assert!(error.to_string().starts_with("IGDB request failed: "));
    assert!(!format!("{error} {error:?}").contains("secret-value"));
    assert!(error.source().is_some());
}
