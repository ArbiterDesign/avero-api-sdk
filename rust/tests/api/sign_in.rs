use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use avero_api::{CallbackParams, Error, Scope, SignIn, Tokens};
use serde_json::json;

use crate::calls::call_signed_in;
use crate::server::{MockServer, PLAYER_ID, REDIRECT_URL, Reply, error, examples, reply};

async fn get_tokens(server: &MockServer, sign_in: &SignIn) -> Tokens {
    let (url, pending) = sign_in.start();
    let params = server.approve(&url);
    sign_in.finish(&params, &pending).await.unwrap()
}

fn refreshes(server: &MockServer) -> usize {
    let requests = server.requests();
    let refresh = Some("refresh_token");
    let refreshes = requests
        .iter()
        .filter(|r| r.form.get("grant_type").map(String::as_str) == refresh);
    refreshes.count()
}

#[tokio::test]
async fn start() {
    let (url, pending) = MockServer::start().await.sign_in().start();
    let url = reqwest::Url::parse(&url).unwrap();
    assert!(
        url.as_str()
            .starts_with("https://developers.avero.gg/authorize?")
    );
    let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(query["client_id"], "app");
    assert_eq!(query["redirect_uri"], REDIRECT_URL);
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["scope"], "identity inventory");
    assert_eq!(query["state"], pending.state);
    assert_eq!(query["code_challenge"].len(), 43);
    assert_eq!(query["code_challenge_method"], "S256");
}

#[tokio::test]
async fn requires_credentials() {
    let server = MockServer::start().await;
    let result = server.sign_in_builder().client_secret("").build();
    assert!(matches!(result, Err(Error::Invalid(_))));
}

#[tokio::test]
async fn finish() {
    let server = MockServer::start().await;
    let tokens = get_tokens(&server, &server.sign_in()).await;
    assert_eq!(tokens.player_id, PLAYER_ID);
    assert_eq!(tokens.scopes, [Scope::Identity, Scope::Inventory]);
    assert_eq!(server.requests()[0].form["redirect_uri"], REDIRECT_URL);
}

#[tokio::test]
async fn finish_checks_the_state() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    let (url, pending) = sign_in.start();
    let params = server.approve(&url);
    for state in [None, Some("x".to_owned())] {
        let params = CallbackParams {
            state,
            ..params.clone()
        };
        let result = sign_in.finish(&params, &pending).await;
        assert!(matches!(result, Err(Error::StateMismatch)));
    }
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn finish_when_cancelled() {
    let sign_in = MockServer::start().await.sign_in();
    let (_, pending) = sign_in.start();
    let params = CallbackParams {
        code: None,
        state: Some(pending.state.clone()),
        error: Some("access_denied".into()),
    };
    let error = sign_in.finish(&params, &pending).await.unwrap_err();
    assert_eq!(error.code(), "access_denied");
}

#[tokio::test]
async fn player() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    let player = sign_in.player(get_tokens(&server, &sign_in).await);
    assert_eq!(player.id(), PLAYER_ID);
    for example in examples() {
        if let Some(method) = &example.signed_in {
            let result = call_signed_in(&player, method).await;
            assert_eq!(result, example.expected(), "{method}");
        }
    }
    let last = server.requests().pop().unwrap();
    assert_eq!(last.token, Some(player.tokens().access_token));
}

#[tokio::test]
async fn refreshes_expired_tokens_once() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    server.expires_in(30);
    let expired = get_tokens(&server, &sign_in).await;
    server.expires_in(3600);

    let saved = Arc::new(Mutex::new(Vec::new()));
    let save = Arc::clone(&saved);
    let player = sign_in.player(expired.clone()).on_refresh(move |tokens| {
        save.lock().unwrap().push(tokens);
        std::future::ready(Ok::<_, Infallible>(()))
    });
    let same_player = sign_in.player(expired.clone());
    let requests: Vec<_> = (0..20)
        .map(|i| {
            let player = if i % 2 == 0 { &player } else { &same_player };
            let player = player.clone();
            tokio::spawn(async move { player.inventory().await })
        })
        .collect();
    for request in requests {
        request.await.unwrap().unwrap();
    }
    sign_in.player(expired.clone()).inventory().await.unwrap();

    assert_eq!(refreshes(&server), 1);
    assert_eq!(*saved.lock().unwrap(), [player.tokens()]);
    assert_ne!(player.tokens().refresh_token, expired.refresh_token);
}

#[tokio::test]
async fn saves_new_tokens_when_the_request_is_dropped() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    server.expires_in(30);
    let expired = get_tokens(&server, &sign_in).await;

    let saved = Arc::new(Mutex::new(None));
    let save = Arc::clone(&saved);
    let player = sign_in.player(expired).on_refresh(move |tokens| {
        *save.lock().unwrap() = Some(tokens);
        std::future::ready(Ok::<_, Infallible>(()))
    });
    let request = tokio::time::timeout(Duration::from_millis(10), player.inventory());
    assert!(request.await.is_err());
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(*saved.lock().unwrap(), Some(player.tokens()));
}

#[tokio::test]
async fn reports_a_failed_save() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    server.expires_in(30);
    let expired = get_tokens(&server, &sign_in).await;
    let player = sign_in
        .player(expired)
        .on_refresh(|_| std::future::ready(Err("no space left")));
    let error = player.inventory().await.unwrap_err();
    assert!(matches!(error, Error::Save(_)));
}

#[tokio::test]
async fn signed_out_player() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    let player = sign_in.player(get_tokens(&server, &sign_in).await);
    player.sign_out().await.unwrap();
    let error = player.inventory().await.unwrap_err();
    assert_eq!(error.code(), "token_invalid");

    let expired = Tokens {
        expires_at: 0,
        ..player.tokens()
    };
    let error = sign_in.player(expired).inventory().await.unwrap_err();
    assert_eq!((error.status(), error.code()), (Some(401), "token_invalid"));
}

#[tokio::test]
async fn token_requests_are_retried_when_rate_limited() {
    let server = MockServer::start().await;
    server.queue(Reply {
        headers: vec![("Retry-After", "1".into())],
        ..reply(429, json!({ "error": "Rate limit exceeded" }))
    });
    get_tokens(&server, &server.sign_in()).await;
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn failed_token_requests_are_not_retried() {
    let server = MockServer::start().await;
    server.queue(error(500, "server_error"));
    let error = server.sign_in().refresh("x").await.unwrap_err();
    assert_eq!(error.status(), Some(500));
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn oauth_errors() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in_builder().client_secret("wrong").build();
    let error = sign_in.unwrap().refresh("x").await.unwrap_err();
    assert_eq!(
        (error.status(), error.code()),
        (Some(401), "invalid_client")
    );
}

#[tokio::test]
async fn secrets_are_not_in_debug_output() {
    let server = MockServer::start().await;
    let sign_in = server.sign_in();
    let tokens = get_tokens(&server, &sign_in).await;
    let player = sign_in.player(tokens.clone());
    let (_, pending) = sign_in.start();
    let output = format!("{sign_in:?} {tokens:?} {player:?} {pending:?}");
    for secret in [
        "secret",
        &tokens.access_token,
        &tokens.refresh_token,
        &pending.verifier,
    ] {
        assert!(!output.contains(secret), "{secret} is in {output}");
    }
}
