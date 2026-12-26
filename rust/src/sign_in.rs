use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::Error;
use crate::http::{ApiClient, Auth, HttpClient, Options, env, lock};

const AUTHORIZE_URL: &str = "https://developers.avero.gg/authorize";
const REFRESH_CACHE: Duration = Duration::from_secs(60);

/// What an app can read about a signed-in player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Scope {
    Identity,
    Inventory,
    Loadouts,
}

impl Scope {
    const ALL: [Self; 3] = [Self::Identity, Self::Inventory, Self::Loadouts];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Inventory => "inventory",
            Self::Loadouts => "loadouts",
        }
    }
}

/// A signed-in player's tokens. Store them on your server.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub player_id: String,
    pub access_token: String,
    /// Single use. Each refresh returns a new one.
    pub refresh_token: String,
    /// Unix timestamp in seconds.
    pub expires_at: u64,
    pub scopes: Vec<Scope>,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens")
            .field("player_id", &self.player_id)
            .field("expires_at", &self.expires_at)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

/// Keep this in the user's session until they come back.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSignIn {
    pub state: String,
    pub verifier: String,
}

impl fmt::Debug for PendingSignIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingSignIn").finish_non_exhaustive()
    }
}

/// The callback's query parameters.
#[derive(Clone, Default, Deserialize)]
pub struct CallbackParams {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

impl fmt::Debug for CallbackParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackParams")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// Sign in with Avero (OAuth 2.0 with PKCE).
#[derive(Clone)]
pub struct SignIn {
    inner: Arc<Inner>,
}

struct Inner {
    http: Arc<HttpClient>,
    client_id: String,
    client_secret: String,
    redirect_url: String,
    scope: String,
    authorize_url: Url,
    refreshes: Mutex<HashMap<String, Arc<Refresh>>>,
}

type Refresh = tokio::sync::Mutex<Option<(Instant, Tokens)>>;

impl SignIn {
    /// Create a client with the ID and secret in the `AVERO_CLIENT_ID` and `AVERO_CLIENT_SECRET`
    /// environment variables. The redirect URL must match one of your app's exactly.
    pub fn from_env(
        redirect_url: impl Into<String>,
        scopes: impl IntoIterator<Item = Scope>,
    ) -> Result<Self, Error> {
        Self::builder(redirect_url).scopes(scopes).build()
    }

    /// The redirect URL must match one of your app's exactly.
    pub fn builder(redirect_url: impl Into<String>) -> SignInBuilder {
        SignInBuilder {
            redirect_url: redirect_url.into(),
            scopes: vec![Scope::Identity],
            client_id: None,
            client_secret: None,
            authorize_url: AUTHORIZE_URL.to_owned(),
            options: Options::default(),
        }
    }

    /// Create an authorization URL. Store the second value in the user's session for
    /// [`finish`](Self::finish).
    pub fn start(&self) -> (String, PendingSignIn) {
        let pending = PendingSignIn {
            state: random_string(),
            verifier: random_string(),
        };
        let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&pending.verifier));
        let mut url = self.inner.authorize_url.clone();
        url.query_pairs_mut()
            .append_pair("client_id", &self.inner.client_id)
            .append_pair("redirect_uri", &self.inner.redirect_url)
            .append_pair("response_type", "code")
            .append_pair("scope", &self.inner.scope)
            .append_pair("state", &pending.state)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
        (url.into(), pending)
    }

    /// Exchange the callback's code for tokens.
    ///
    /// # Errors
    ///
    /// [`Error::SignIn`] if the player cancelled, and [`Error::StateMismatch`] if the state is
    /// wrong.
    pub async fn finish(
        &self,
        params: &CallbackParams,
        pending: &PendingSignIn,
    ) -> Result<Tokens, Error> {
        if pending.state.is_empty() || params.state.as_ref() != Some(&pending.state) {
            return Err(Error::StateMismatch);
        }
        if let Some(error) = &params.error {
            return Err(Error::SignIn(error.clone()));
        }
        self.request_tokens(&[
            ("grant_type", "authorization_code"),
            ("code", params.code.as_deref().unwrap_or_default()),
            ("redirect_uri", &self.inner.redirect_url),
            ("code_verifier", &pending.verifier),
        ])
        .await
    }

    /// Create a client for a signed-in player. The access token is refreshed when it expires.
    pub fn player(&self, tokens: Tokens) -> SignedInPlayer {
        let session = Arc::new(Session {
            sign_in: self.clone(),
            tokens: Mutex::new(tokens),
            refreshing: tokio::sync::Mutex::default(),
            save: OnceLock::new(),
        });
        let auth = Auth::Player(Arc::clone(&session));
        SignedInPlayer {
            id: session.tokens().player_id,
            api: ApiClient::new(Arc::clone(&self.inner.http), auth, false),
            session,
        }
    }

    /// Get a new pair of tokens. [`player`](Self::player) does this automatically.
    pub async fn refresh(&self, refresh_token: &str) -> Result<Tokens, Error> {
        // Using a refresh token twice revokes the player's tokens, so concurrent calls share one
        let refresh = {
            let mut refreshes = lock(&self.inner.refreshes);
            refreshes.retain(|_, refresh| Arc::strong_count(refresh) > 1 || is_recent(refresh));
            Arc::clone(refreshes.entry(refresh_token.to_owned()).or_default())
        };
        let mut finished = refresh.lock().await;
        if let Some((_, tokens)) = &*finished {
            return Ok(tokens.clone());
        }
        let tokens = self
            .request_tokens(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
            ])
            .await?;
        *finished = Some((Instant::now(), tokens.clone()));
        Ok(tokens)
    }

    /// Revoke all of your app's tokens for a player, given either of their tokens.
    pub async fn revoke(&self, token: &str) -> Result<(), Error> {
        self.post("/v1/oauth/revoke", &[("token", token)]).await?;
        Ok(())
    }

    async fn request_tokens(&self, params: &[(&str, &str)]) -> Result<Tokens, Error> {
        #[derive(Deserialize)]
        struct Response {
            player_id: String,
            access_token: String,
            refresh_token: String,
            expires_in: u64,
            scope: String,
        }
        let body = self.post("/v1/oauth/token", params).await?;
        let response: Response = serde_json::from_str(&body)?;
        let scopes = Scope::ALL.into_iter();
        Ok(Tokens {
            player_id: response.player_id,
            access_token: response.access_token,
            refresh_token: response.refresh_token,
            expires_at: now() + response.expires_in,
            scopes: scopes
                .filter(|scope| response.scope.split(' ').any(|s| s == scope.as_str()))
                .collect(),
        })
    }

    async fn post(&self, path: &str, params: &[(&str, &str)]) -> Result<String, Error> {
        let mut form = params.to_vec();
        form.push(("client_id", &self.inner.client_id));
        form.push(("client_secret", &self.inner.client_secret));
        self.inner.http.post(path, &form).await
    }
}

impl fmt::Debug for SignIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignIn")
            .field("client_id", &self.inner.client_id)
            .finish_non_exhaustive()
    }
}

/// Options for [`SignIn`].
pub struct SignInBuilder {
    redirect_url: String,
    scopes: Vec<Scope>,
    client_id: Option<String>,
    client_secret: Option<String>,
    authorize_url: String,
    options: Options,
}

impl SignInBuilder {
    /// Defaults to [`Scope::Identity`].
    pub fn scopes(mut self, scopes: impl IntoIterator<Item = Scope>) -> Self {
        self.scopes = scopes.into_iter().collect();
        self
    }

    /// Defaults to the `AVERO_CLIENT_ID` environment variable.
    pub fn client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(client_id.into());
        self
    }

    /// Defaults to the `AVERO_CLIENT_SECRET` environment variable.
    pub fn client_secret(mut self, client_secret: impl Into<String>) -> Self {
        self.client_secret = Some(client_secret.into());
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

    /// Authorization page URL. Defaults to <https://developers.avero.gg/authorize>.
    pub fn authorize_url(mut self, authorize_url: impl Into<String>) -> Self {
        self.authorize_url = authorize_url.into();
        self
    }

    pub fn build(self) -> Result<SignIn, Error> {
        let missing = Error::Invalid(
            "missing client ID or secret, set AVERO_CLIENT_ID and AVERO_CLIENT_SECRET",
        );
        let client_id = env(self.client_id, "AVERO_CLIENT_ID");
        let client_secret = env(self.client_secret, "AVERO_CLIENT_SECRET");
        let (Some(client_id), Some(client_secret)) = (client_id, client_secret) else {
            return Err(missing);
        };
        let scopes: Vec<_> = self.scopes.into_iter().map(Scope::as_str).collect();
        Ok(SignIn {
            inner: Arc::new(Inner {
                http: HttpClient::new(self.options)?,
                client_id,
                client_secret,
                redirect_url: self.redirect_url,
                scope: scopes.join(" "),
                authorize_url: Url::parse(&self.authorize_url)
                    .map_err(|_| Error::Invalid("invalid authorization URL"))?,
                refreshes: Mutex::default(),
            }),
        })
    }
}

impl fmt::Debug for SignInBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignInBuilder").finish_non_exhaustive()
    }
}

/// A signed-in player.
#[derive(Clone)]
pub struct SignedInPlayer {
    pub(crate) id: String,
    pub(crate) api: ApiClient,
    session: Arc<Session>,
}

impl SignedInPlayer {
    /// Set a callback that saves the new tokens after each refresh.
    pub fn on_refresh<F, Fut, E>(self, save: F) -> Self
    where
        F: Fn(Tokens) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<BoxError> + 'static,
    {
        let save: Save = Box::new(move |tokens| {
            let saved = save(tokens);
            Box::pin(async move { saved.await.map_err(Into::into) })
        });
        let _ = self.session.save.set(save);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn tokens(&self) -> Tokens {
        self.session.tokens()
    }

    /// Revoke the player's tokens.
    pub async fn sign_out(&self) -> Result<(), Error> {
        let tokens = self.tokens();
        self.session.sign_in.revoke(&tokens.refresh_token).await
    }
}

impl fmt::Debug for SignedInPlayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedInPlayer")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

type BoxError = Box<dyn std::error::Error + Send + Sync>;
type SaveFuture = Pin<Box<dyn Future<Output = Result<(), BoxError>> + Send>>;
type Save = Box<dyn Fn(Tokens) -> SaveFuture + Send + Sync>;

pub(crate) struct Session {
    sign_in: SignIn,
    tokens: Mutex<Tokens>,
    refreshing: tokio::sync::Mutex<()>,
    save: OnceLock<Save>,
}

impl Session {
    fn tokens(&self) -> Tokens {
        lock(&self.tokens).clone()
    }

    fn current_token(&self) -> Option<String> {
        let tokens = lock(&self.tokens);
        (tokens.expires_at > now() + 60).then(|| tokens.access_token.clone())
    }

    pub async fn access_token(self: &Arc<Self>) -> Result<String, Error> {
        if let Some(token) = self.current_token() {
            return Ok(token);
        }
        // Runs to the end if the caller is dropped, or the new refresh token would be lost
        let session = Arc::clone(self);
        match tokio::spawn(async move { session.refresh().await }).await {
            Ok(token) => token,
            Err(error) => std::panic::resume_unwind(error.into_panic()),
        }
    }

    async fn refresh(&self) -> Result<String, Error> {
        let _refreshing = self.refreshing.lock().await;
        if let Some(token) = self.current_token() {
            return Ok(token);
        }
        let refresh_token = self.tokens().refresh_token;
        let tokens = match self.sign_in.refresh(&refresh_token).await {
            Err(error) if error.code() == "invalid_grant" => {
                let message = "the player needs to sign in again";
                return Err(Error::api(401, "token_invalid", message));
            }
            tokens => tokens?,
        };
        *lock(&self.tokens) = tokens.clone();
        let access_token = tokens.access_token.clone();
        if let Some(save) = self.save.get() {
            save(tokens).await.map_err(Error::Save)?;
        }
        Ok(access_token)
    }
}

fn is_recent(refresh: &Refresh) -> bool {
    let finished = refresh.try_lock();
    finished.is_ok_and(|refresh| {
        refresh
            .as_ref()
            .is_some_and(|(at, _)| at.elapsed() < REFRESH_CACHE)
    })
}

fn now() -> u64 {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH);
    since_epoch.map_or(0, |time| time.as_secs())
}

fn random_string() -> String {
    BASE64_URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}
