use std::time::{Duration, Instant};

use avero_api::{Avero, Error, PlayerMatchesOptions, StatsWeaponsOptions};
use serde_json::json;

use crate::calls::call;
use crate::server::{MockServer, PLAYER_ID, Reply, error, examples, floats, reply};

fn matches(page: u32, ids: &[&str]) -> Reply {
    let example = examples().into_iter().find(|e| e.method == "matches");
    let item = &example.unwrap().body["matches"][0];
    let items: Vec<_> = ids
        .iter()
        .map(|id| {
            let mut item = item.clone();
            item["id"] = json!(id);
            item
        })
        .collect();
    let body = json!({ "page": page, "totalPages": 3, "matches": items });
    reply(200, body)
}

#[tokio::test]
async fn every_endpoint() {
    for example in examples() {
        if example.method.is_empty() || example.resource == "app" {
            continue;
        }
        let server = MockServer::start().await;
        let result = call(&server.client(), &example).await;
        assert_eq!(result, example.expected(), "{}", example.path);

        let requests = server.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].token.as_deref(), Some("avk_live_test"));
        let query: Vec<_> = example.query.iter().collect();
        let expected = match query.as_slice() {
            [] if example.paginated == Some(true) => format!("{}?page=1", example.path),
            [] => example.path,
            [(name, value)] => format!("{}?{name}={value}", example.path),
            _ => unreachable!(),
        };
        assert_eq!(requests[0].url, expected);
    }
}

#[tokio::test]
async fn app() {
    let server = MockServer::start().await;
    let example = examples().into_iter().find(|e| e.resource == "app");
    let app = server.client().app().await.unwrap();
    let app = serde_json::to_value(app).unwrap();
    assert_eq!(floats(&app), example.unwrap().expected());
}

#[tokio::test]
async fn omits_unset_options() {
    let server = MockServer::start().await;
    let options = StatsWeaponsOptions {
        days: Some(7),
        mode: Some("ffa".into()),
        ..Default::default()
    };
    server.client().stats().weapons(options).await.unwrap();
    let url = &server.requests()[0].url;
    assert_eq!(url, "/v1/stats/weapons?days=7&mode=ffa");
}

#[tokio::test]
async fn encodes_ids() {
    let server = MockServer::start().await;
    let result = server.client().players().get("../app?x=1").await;
    assert_eq!(result.unwrap_err().code(), "not_found");
    assert_eq!(server.requests()[0].url, "/v1/u/..%2Fapp%3Fx%3D1");
}

#[tokio::test]
async fn rejects_invalid_ids() {
    let server = MockServer::start().await;
    let client = server.client();
    for id in ["", " ", ".", ".."] {
        let error = client.players().get(id).await.unwrap_err();
        assert!(matches!(error, Error::Invalid(_)), "{id:?}");
        let error = client.players().stats(id).await.unwrap_err();
        assert!(matches!(error, Error::Invalid(_)), "{id:?}");
    }
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn waits_for_retry_after() {
    let server = MockServer::start().await;
    server.queue(Reply {
        headers: vec![("Retry-After", "1".into())],
        ..error(429, "minute_limit")
    });
    let start = Instant::now();
    server.client().app().await.unwrap();
    assert!(start.elapsed() > Duration::from_millis(950));
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn retries_failures() {
    let html = Reply {
        body: "<html>".into(),
        ..error(502, "")
    };
    let truncated = Reply {
        body: r#"{"id":"ab"#.into(),
        ..error(200, "")
    };
    for failure in [error(500, "server_error"), html, truncated] {
        let server = MockServer::start().await;
        server.queue(failure);
        server.client().app().await.unwrap();
        assert_eq!(server.requests().len(), 2);
    }
}

#[tokio::test]
async fn returns_the_error_after_the_last_retry() {
    let server = MockServer::start().await;
    server.queue(error(500, "server_error"));
    server.queue(error(500, "server_error"));
    let client = server.builder().retries(1).build().unwrap();
    let error = client.app().await.unwrap_err();
    assert_eq!((error.status(), error.code()), (Some(500), "server_error"));
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn does_not_retry_other_errors() {
    let server = MockServer::start().await;
    let error = server.client().players().get("unknown").await.unwrap_err();
    assert_eq!((error.status(), error.code()), (Some(404), "not_found"));
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn does_not_retry_the_monthly_limit() {
    let server = MockServer::start().await;
    let details =
        json!({ "code": "month_limit", "message": "", "resetsAt": "2027-01-01T00:00:00.000Z" });
    server.queue(reply(429, json!({ "error": details })));
    let error = server.client().app().await.unwrap_err();
    let Error::Api { resets_at, .. } = &error else {
        panic!("{error:?}")
    };
    assert_eq!(resets_at.as_deref(), Some("2027-01-01T00:00:00.000Z"));
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn does_not_wait_longer_than_a_minute() {
    let server = MockServer::start().await;
    server.queue(Reply {
        headers: vec![("Retry-After", "3600".into())],
        ..error(429, "minute_limit")
    });
    let error = server.client().app().await.unwrap_err();
    assert_eq!(error.code(), "minute_limit");
}

#[tokio::test]
async fn times_out() {
    let server = MockServer::start().await;
    server.queue(None);
    let builder = server.builder().timeout(Duration::from_millis(100));
    let error = builder.retries(0).build().unwrap().app().await.unwrap_err();
    assert!(matches!(error, Error::Timeout(_)));
}

#[tokio::test]
async fn connection_errors() {
    let builder = Avero::builder().key("x").base_url("http://127.0.0.1:1");
    let error = builder.retries(0).build().unwrap().app().await.unwrap_err();
    assert_eq!((error.status(), error.code()), (None, "network_error"));
}

#[tokio::test]
async fn unknown_values_and_fields() {
    let server = MockServer::start().await;
    let mut body = matches(1, &["a"]).body;
    body = body.replace(r#""result":"win""#, r#""result":"forfeit","new":1"#);
    server.queue(Reply {
        body,
        ..reply(200, json!(null))
    });
    let list = server
        .client()
        .players()
        .matches(PLAYER_ID, Default::default());
    let page = list.page(1).await.unwrap();
    assert_eq!(page.items[0].result, avero_api::types::MatchResult::Unknown);
}

#[tokio::test]
async fn cache() {
    let server = MockServer::start().await;
    let client = server.client();
    client.game().maps().await.unwrap();
    client.game().maps().await.unwrap();
    assert_eq!(server.requests().len(), 2, "off by default");

    let server = MockServer::start().await;
    let client = server.builder().cache(true).retries(0).build().unwrap();
    server.queue(error(500, "server_error"));
    client.game().maps().await.unwrap_err();
    let first = client.game().maps().await.unwrap();
    assert_eq!(client.clone().game().maps().await.unwrap(), first);
    assert_eq!(server.requests().len(), 2, "errors aren't cached");
    client.app().await.unwrap();
    client.app().await.unwrap();
    assert_eq!(server.requests().len(), 4, "app() isn't cached");
}

#[tokio::test]
async fn pagination() {
    let server = MockServer::start().await;
    server.queue(matches(1, &["f", "e"]));
    server.queue(matches(2, &["e", "d"]));
    server.queue(matches(3, &["c"]));
    let options = PlayerMatchesOptions {
        mode: Some("ffa".into()),
        ..Default::default()
    };
    let mut list = server.client().players().matches(PLAYER_ID, options);
    let mut ids = Vec::new();
    while let Some(item) = list.next().await.unwrap() {
        ids.push(item.id);
    }
    assert_eq!(ids, ["f", "e", "d", "c"]);
    assert!(list.next().await.unwrap().is_none());
    let urls: Vec<_> = server.requests().into_iter().map(|r| r.url).collect();
    let expected = [1, 2, 3].map(|n| format!("/v1/u/{PLAYER_ID}/matches?mode=ffa&page={n}"));
    assert_eq!(urls, expected);
}

#[tokio::test]
async fn take() {
    let server = MockServer::start().await;
    server.queue(matches(1, &["f", "e"]));
    server.queue(matches(2, &["d", "c"]));
    let client = server.client();
    let list = || client.players().matches(PLAYER_ID, Default::default());
    assert_eq!(list().take(3).await.unwrap().len(), 3);
    assert_eq!(list().take(0).await.unwrap().len(), 0);
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn concurrent_requests() {
    let server = MockServer::start().await;
    let client = server.client();
    let (weapons, maps) = tokio::join!(client.game().weapons(), client.game().maps());
    assert!(!weapons.unwrap().is_empty() && !maps.unwrap().is_empty());
    let spawned = tokio::spawn(async move { client.game().modes().await });
    assert!(!spawned.await.unwrap().unwrap().is_empty());
}

#[tokio::test]
async fn rate_limits() {
    let server = MockServer::start().await;
    let client = server.client();
    assert!(client.rate_limits().is_none());
    client.app().await.unwrap();
    let limits = client.rate_limits().unwrap();
    assert_eq!((limits.per_minute, limits.resets_in), (60, 42));
    assert_eq!(limits.remaining_this_minute, 59);
    assert_eq!(limits.per_month, 10_000);
    assert_eq!(limits.remaining_this_month, 9_990);
}

#[test]
fn key_is_required() {
    assert!(matches!(Avero::new(" "), Err(Error::Invalid(_))));
}

#[test]
fn key_is_not_in_debug_output() {
    let client = Avero::new("avk_live_test").unwrap();
    assert!(!format!("{client:?}").contains("avk_live"));
    let builder = Avero::builder().key("avk_live_test");
    assert!(!format!("{builder:?}").contains("avk_live"));
}

#[test]
fn requires_https() {
    let build = |url: &str| Avero::builder().key("x").base_url(url).build();
    assert!(build("http://api.example.com").is_err());
    assert!(build("http://localhost:8080").is_ok());
}
