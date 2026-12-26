use std::fmt;
use std::time::Duration;

use crate::error::Error;
use crate::http::{ApiClient, Auth, HttpClient, Options, Query, RateLimits, env};
use crate::resources::{Game, Matches, Players, Stats};
use crate::types::App;

/// Avero API client. Cloning it is cheap and shares the cache and connections.
#[derive(Clone)]
pub struct Avero {
    api: ApiClient,
}

impl Avero {
    /// Create a client with the default options.
    pub fn new(key: impl Into<String>) -> Result<Self, Error> {
        Self::builder().key(key).build()
    }

    /// Create a client with the key in the `AVERO_KEY` environment variable.
    pub fn from_env() -> Result<Self, Error> {
        Self::builder().build()
    }

    pub fn builder() -> AveroBuilder {
        AveroBuilder::default()
    }

    pub fn players(&self) -> Players<'_> {
        Players { api: &self.api }
    }

    pub fn matches(&self) -> Matches<'_> {
        Matches { api: &self.api }
    }

    pub fn stats(&self) -> Stats<'_> {
        Stats { api: &self.api }
    }

    pub fn game(&self) -> Game<'_> {
        Game { api: &self.api }
    }

    /// Get your app, plan and remaining requests.
    pub async fn app(&self) -> Result<App, Error> {
        self.api.get("/v1/app", Query::new(), 0).await
    }

    /// Rate limits from the last response, or `None` before the first request.
    pub fn rate_limits(&self) -> Option<RateLimits> {
        self.api.rate_limits()
    }
}

impl fmt::Debug for Avero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Avero").finish_non_exhaustive()
    }
}

/// Options for [`Avero`].
#[derive(Default)]
pub struct AveroBuilder {
    key: Option<String>,
    cache: bool,
    options: Options,
}

impl AveroBuilder {
    /// API key. Defaults to the `AVERO_KEY` environment variable.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Cache responses in memory. Defaults to false.
    pub fn cache(mut self, cache: bool) -> Self {
        self.cache = cache;
        self
    }

    /// Request timeout. Defaults to 10 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.options.timeout = timeout;
        self
    }

    /// Number of retries for rate limits, server errors and network errors. Defaults to 3.
    pub fn retries(mut self, retries: u32) -> Self {
        self.options.retries = retries;
        self
    }

    /// API base URL. Defaults to <https://api.avero.gg>.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.options.base_url = base_url.into();
        self
    }

    pub fn build(self) -> Result<Avero, Error> {
        let key = env(self.key, "AVERO_KEY").ok_or(Error::Invalid(
            "missing API key, set AVERO_KEY or pass it to the client",
        ))?;
        let http = HttpClient::new(self.options)?;
        Ok(Avero {
            api: ApiClient::new(http, Auth::Key(key), self.cache),
        })
    }
}

impl fmt::Debug for AveroBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AveroBuilder").finish_non_exhaustive()
    }
}
