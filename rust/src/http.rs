use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{RequestBuilder, Url, redirect};
use serde::Deserialize;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::Value;

use crate::error::Error;
use crate::paginator::Paginator;
use crate::sign_in::Session;

const USER_AGENT: &str = concat!("avero-api-rust/", env!("CARGO_PKG_VERSION"));
const MAX_RETRY_WAIT: Duration = Duration::from_secs(60);
const MAX_CACHE_ENTRIES: usize = 1000;
const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub(crate) type Query = Vec<(&'static str, Option<String>)>;

/// Rate limits from a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RateLimits {
    pub per_minute: u64,
    pub remaining_this_minute: u64,
    /// Seconds until the minute limit resets.
    pub resets_in: u64,
    pub per_month: u64,
    pub remaining_this_month: u64,
}

pub(crate) struct Options {
    pub timeout: Duration,
    pub retries: u32,
    pub base_url: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            retries: 3,
            base_url: "https://api.avero.gg".to_owned(),
        }
    }
}

pub(crate) fn env(value: Option<String>, name: &str) -> Option<String> {
    let value = value.or_else(|| std::env::var(name).ok())?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

pub(crate) fn encode_id(id: &str) -> String {
    utf8_percent_encode(id.trim(), UNRESERVED).to_string()
}

pub(crate) fn text<T: ToString>(value: Option<T>) -> Option<String> {
    value.map(|value| value.to_string())
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) struct HttpClient {
    client: reqwest::Client,
    base_url: String,
    timeout: Duration,
    retries: u32,
}

impl HttpClient {
    pub fn new(options: Options) -> Result<Arc<Self>, Error> {
        let url = Url::parse(&options.base_url).map_err(|_| Error::Invalid("invalid base URL"))?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1"));
        if url.scheme() != "https" && !local {
            return Err(Error::Invalid("the base URL must use https"));
        }
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(options.timeout)
            .redirect(redirect::Policy::none())
            .build()
            .map_err(Error::Network)?;
        Ok(Arc::new(Self {
            client,
            base_url: options.base_url.trim_end_matches('/').to_owned(),
            timeout: options.timeout,
            retries: options.retries,
        }))
    }

    async fn get(&self, path: &str, token: &str) -> Result<(HeaderMap, String), Error> {
        let url = format!("{}{path}", self.base_url);
        self.send(true, || self.client.get(&url).bearer_auth(token))
            .await
    }

    pub async fn post(&self, path: &str, form: &[(&str, &str)]) -> Result<String, Error> {
        let url = format!("{}{path}", self.base_url);
        // Codes and refresh tokens are single use, so a POST is only retried if it was rate limited
        let (_, body) = self
            .send(false, || self.client.post(&url).form(form))
            .await?;
        Ok(body)
    }

    async fn send(
        &self,
        retry_failures: bool,
        request: impl Fn() -> RequestBuilder,
    ) -> Result<(HeaderMap, String), Error> {
        let mut attempt = 0;
        loop {
            let (error, retry_after) = match self.try_send(request()).await {
                Ok(response) => return Ok(response),
                Err(failure) => failure,
            };
            let retryable = match &error {
                Error::Api { code, .. } if code == "minute_limit" => true,
                Error::Api { status, .. } => retry_failures && *status >= 500,
                _ => retry_failures,
            };
            let delay = retry_after.unwrap_or(Duration::from_secs(1 << attempt.min(6)));
            if !retryable || attempt >= self.retries || delay > MAX_RETRY_WAIT {
                return Err(error);
            }
            tokio::time::sleep(delay).await;
            attempt += 1;
        }
    }

    async fn try_send(
        &self,
        request: RequestBuilder,
    ) -> Result<(HeaderMap, String), (Error, Option<Duration>)> {
        let failed = |error: reqwest::Error| {
            let error = if error.is_timeout() {
                Error::Timeout(self.timeout)
            } else {
                Error::Network(error)
            };
            (error, None)
        };
        let response = request.send().await.map_err(failed)?;
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.text().await.map_err(failed)?;
        if !status.is_success() {
            let retry_after = headers
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok()?.parse().ok())
                .map(Duration::from_secs);
            return Err((parse_error(status.as_u16(), &body), retry_after));
        }
        serde_json::from_str::<IgnoredAny>(&body).map_err(|error| (error.into(), None))?;
        Ok((headers, body))
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorBody {
    Api {
        error: ErrorDetails,
    },
    OAuth {
        error: String,
        error_description: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErrorDetails {
    code: String,
    message: String,
    resets_at: Option<String>,
}

fn parse_error(status: u16, body: &str) -> Error {
    match serde_json::from_str(body) {
        Ok(ErrorBody::Api { error }) => Error::Api {
            status,
            code: error.code,
            message: error.message,
            resets_at: error.resets_at,
        },
        Ok(ErrorBody::OAuth {
            error,
            error_description,
        }) => Error::api(status, &error, error_description),
        Err(_) if status == 429 => Error::api(status, "minute_limit", "too many requests"),
        Err(_) => {
            let code = if status >= 500 {
                "server_error"
            } else {
                "unexpected_response"
            };
            Error::api(status, code, format!("the API returned status {status}"))
        }
    }
}

pub(crate) enum Auth {
    Key(String),
    Player(Arc<Session>),
}

#[derive(Clone)]
pub(crate) struct ApiClient {
    inner: Arc<Inner>,
}

struct Inner {
    http: Arc<HttpClient>,
    auth: Auth,
    cache: Option<Mutex<HashMap<String, (Instant, String)>>>,
    rate_limits: Mutex<Option<RateLimits>>,
}

impl ApiClient {
    pub fn new(http: Arc<HttpClient>, auth: Auth, cache: bool) -> Self {
        Self {
            inner: Arc::new(Inner {
                http,
                auth,
                cache: cache.then(Mutex::default),
                rate_limits: Mutex::default(),
            }),
        }
    }

    pub fn rate_limits(&self) -> Option<RateLimits> {
        *lock(&self.inner.rate_limits)
    }

    pub async fn get<T: DeserializeOwned>(
        &self,
        path: impl Into<String>,
        query: Query,
        ttl: u64,
    ) -> Result<T, Error> {
        let body = self.fetch(build_url(path.into(), query)?, ttl).await?;
        Ok(serde_json::from_str(&body)?)
    }

    pub async fn list<T: DeserializeOwned>(
        &self,
        path: impl Into<String>,
        key: &str,
        query: Query,
        ttl: u64,
    ) -> Result<Vec<T>, Error> {
        let mut body: Value = self.get(path, query, ttl).await?;
        Ok(serde_json::from_value(body[key].take())?)
    }

    pub fn paginate<T: DeserializeOwned>(
        &self,
        path: impl Into<String>,
        key: &'static str,
        query: Query,
        ttl: u64,
    ) -> Paginator<T> {
        Paginator::new(self.clone(), path.into(), key, query, ttl)
    }

    async fn fetch(&self, url: String, ttl: u64) -> Result<String, Error> {
        let cache = self.inner.cache.as_ref().filter(|_| ttl > 0);
        if let Some(cache) = cache
            && let Some((expires, body)) = lock(cache).get(&url)
            && *expires > Instant::now()
        {
            return Ok(body.clone());
        }

        let token = match &self.inner.auth {
            Auth::Key(key) => key.clone(),
            Auth::Player(session) => session.access_token().await?,
        };
        let (headers, body) = self.inner.http.get(&url, &token).await?;
        if let Some(limits) = parse_rate_limits(&headers) {
            *lock(&self.inner.rate_limits) = Some(limits);
        }
        if let Some(cache) = cache {
            let mut cache = lock(cache);
            let now = Instant::now();
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.retain(|_, (expires, _)| *expires > now);
            }
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
            cache.insert(url, (now + Duration::from_secs(ttl), body.clone()));
        }
        Ok(body)
    }
}

fn build_url(path: String, query: Query) -> Result<String, Error> {
    if path.split('/').skip(1).any(str::is_empty) {
        return Err(Error::Invalid("ID can't be empty"));
    }
    // A URL parser would treat these as "go up a level"
    if path.split('/').any(|part| matches!(part, "." | "..")) {
        return Err(Error::Invalid("invalid ID"));
    }
    let query: Vec<_> = query
        .iter()
        .filter_map(|(name, value)| Some(format!("{name}={}", encode_id(value.as_ref()?))))
        .collect();
    if query.is_empty() {
        return Ok(path);
    }
    Ok(format!("{path}?{}", query.join("&")))
}

fn parse_rate_limits(headers: &HeaderMap) -> Option<RateLimits> {
    let number = |name: &str| headers.get(name)?.to_str().ok()?.parse().ok();
    Some(RateLimits {
        per_minute: number("RateLimit-Limit")?,
        remaining_this_minute: number("RateLimit-Remaining")?,
        resets_in: number("RateLimit-Reset")?,
        per_month: number("X-Quota-Limit")?,
        remaining_this_month: number("X-Quota-Remaining")?,
    })
}
