use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use avero_api::{Avero, AveroBuilder, CallbackParams, SignIn, SignInBuilder};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::response::Response;
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const PLAYER_ID: &str = "66bc9f21d4a07be3905c1e42";
pub const REDIRECT_URL: &str = "http://localhost:3000/callback";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Example {
    pub path: String,
    pub resource: String,
    pub method: String,
    pub signed_in: Option<String>,
    pub args: Vec<Value>,
    pub query: HashMap<String, String>,
    pub list: Option<String>,
    pub paginated: Option<bool>,
    pub body: Value,
}

impl Example {
    pub fn expected(&self) -> Value {
        match &self.list {
            Some(list) => floats(&self.body[list]),
            None => floats(&self.body),
        }
    }
}

pub fn examples() -> Vec<Example> {
    serde_json::from_str(include_str!("examples.json")).unwrap()
}

/// Whole numbers and decimals compare as equal.
pub fn floats(value: &Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64()),
        Value::Array(items) => items.iter().map(floats).collect(),
        Value::Object(fields) => fields.iter().map(|(k, v)| (k.clone(), floats(v))).collect(),
        other => other.clone(),
    }
}

#[derive(Debug, Clone)]
pub struct Received {
    pub url: String,
    pub token: Option<String>,
    pub form: HashMap<String, String>,
}

pub struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

pub fn reply(status: u16, body: Value) -> Reply {
    Reply {
        status,
        headers: vec![],
        body: body.to_string(),
    }
}

pub fn error(status: u16, code: &str) -> Reply {
    let details = json!({ "code": code, "message": code });
    reply(status, json!({ "error": details }))
}

#[derive(Default)]
struct Shared {
    requests: Vec<Received>,
    queue: VecDeque<Option<Reply>>,
    codes: HashMap<String, String>,
    access_tokens: HashSet<String>,
    refresh_tokens: HashMap<String, bool>,
    expires_in: u64,
    issued: u32,
}

#[derive(Clone)]
pub struct MockServer {
    pub url: String,
    shared: Arc<Mutex<Shared>>,
}

impl MockServer {
    pub async fn start() -> Self {
        let shared = Arc::new(Mutex::new(Shared {
            expires_in: 3600,
            ..Default::default()
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let app = Router::new()
            .fallback(handle)
            .with_state(Arc::clone(&shared));
        tokio::spawn(async move { axum::serve(listener, app).await });
        Self { url, shared }
    }

    pub fn client(&self) -> Avero {
        self.builder().build().unwrap()
    }

    pub fn builder(&self) -> AveroBuilder {
        Avero::builder().key("avk_live_test").base_url(&self.url)
    }

    pub fn sign_in(&self) -> SignIn {
        self.sign_in_builder().build().unwrap()
    }

    pub fn sign_in_builder(&self) -> SignInBuilder {
        use avero_api::Scope::{Identity, Inventory};
        SignIn::builder(REDIRECT_URL)
            .scopes([Identity, Inventory])
            .client_id("app")
            .client_secret("secret")
            .base_url(&self.url)
    }

    /// Send this instead of the usual response to the next request. `None` never responds.
    pub fn queue(&self, reply: impl Into<Option<Reply>>) {
        self.shared.lock().unwrap().queue.push_back(reply.into());
    }

    pub fn requests(&self) -> Vec<Received> {
        self.shared.lock().unwrap().requests.clone()
    }

    pub fn expires_in(&self, seconds: u64) {
        self.shared.lock().unwrap().expires_in = seconds;
    }

    /// What the authorization page sends back once the player approves.
    pub fn approve(&self, url: &str) -> CallbackParams {
        let url = reqwest::Url::parse(url).unwrap();
        let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
        let mut shared = self.shared.lock().unwrap();
        shared.issued += 1;
        let code = format!("code_{}", shared.issued);
        let challenge = query["code_challenge"].clone();
        shared.codes.insert(code.clone(), challenge);
        CallbackParams {
            code: Some(code),
            state: Some(query["state"].clone()),
            error: None,
        }
    }
}

async fn handle(State(shared): State<Arc<Mutex<Shared>>>, request: Request) -> Response {
    let url = request.uri().to_string();
    let authorization = request.headers().get("authorization");
    let token = authorization.map(|value| value.to_str().unwrap().replace("Bearer ", ""));
    let body = to_bytes(request.into_body(), 100_000).await.unwrap();
    let form = reqwest::Url::parse(&format!("http://x?{}", String::from_utf8_lossy(&body)));
    let form: HashMap<_, _> = form.unwrap().query_pairs().into_owned().collect();

    let queued = {
        let mut shared = shared.lock().unwrap();
        shared.requests.push(Received {
            url: url.clone(),
            token: token.clone(),
            form: form.clone(),
        });
        shared.queue.pop_front()
    };
    let reply = match queued {
        Some(Some(reply)) => reply,
        Some(None) => std::future::pending().await,
        None if url.starts_with("/v1/oauth/") => {
            // Long enough for concurrent refreshes to overlap
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            shared.lock().unwrap().oauth(&url, &form)
        }
        None => shared.lock().unwrap().data(&url, token.as_deref()),
    };
    let mut response = Response::builder().status(reply.status);
    for (name, value) in reply.headers {
        response = response.header(name, value);
    }
    response.body(Body::from(reply.body)).unwrap()
}

impl Shared {
    fn data(&self, url: &str, token: Option<&str>) -> Reply {
        let token = token.unwrap_or_default();
        if token != "avk_live_test" && !self.access_tokens.contains(token) {
            return error(401, "token_invalid");
        }
        let path = url.split('?').next().unwrap();
        let Some(example) = examples().into_iter().find(|e| e.path == path) else {
            return error(404, "not_found");
        };
        let limits = [
            ("RateLimit-Limit", "60"),
            ("RateLimit-Remaining", "59"),
            ("RateLimit-Reset", "42"),
            ("X-Quota-Limit", "10000"),
            ("X-Quota-Remaining", "9990"),
        ];
        Reply {
            headers: limits.map(|(name, value)| (name, value.into())).into(),
            ..reply(200, example.body)
        }
    }

    fn oauth(&mut self, url: &str, form: &HashMap<String, String>) -> Reply {
        let failed = |status, code: &str| {
            let body = json!({ "error": code, "error_description": code });
            reply(status, body)
        };
        let field = |name: &str| form.get(name).cloned().unwrap_or_default();
        if field("client_id") != "app" || field("client_secret") != "secret" {
            return failed(401, "invalid_client");
        }
        if url == "/v1/oauth/revoke" {
            self.access_tokens.clear();
            self.refresh_tokens.clear();
            return reply(200, json!({}));
        }
        let valid = match field("grant_type").as_str() {
            "authorization_code" => {
                let hash = Sha256::digest(field("code_verifier"));
                let challenge = BASE64_URL_SAFE_NO_PAD.encode(hash);
                self.codes.remove(&field("code")) == Some(challenge)
            }
            "refresh_token" => {
                let used = self.refresh_tokens.insert(field("refresh_token"), true);
                used == Some(false)
            }
            _ => false,
        };
        if !valid {
            return failed(400, "invalid_grant");
        }
        self.issued += 1;
        let access = format!("access_{}", self.issued);
        let refresh = format!("refresh_{}", self.issued);
        self.access_tokens.insert(access.clone());
        self.refresh_tokens.insert(refresh.clone(), false);
        reply(
            200,
            json!({
                "player_id": PLAYER_ID,
                "access_token": access,
                "refresh_token": refresh,
                "expires_in": self.expires_in,
                "scope": "identity inventory",
            }),
        )
    }
}
