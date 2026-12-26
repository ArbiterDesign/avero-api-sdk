use std::time::Duration;

/// Errors returned by the client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API returned an error.
    #[error("{message}")]
    Api {
        /// HTTP status.
        status: u16,
        /// Error code, see <https://developers.avero.gg/docs/errors>.
        code: String,
        message: String,
        /// When the monthly limit resets. Only set for `month_limit`.
        resets_at: Option<String>,
    },
    /// There was no response in time.
    #[error("no response after {0:?}")]
    Timeout(Duration),
    /// The API couldn't be reached.
    #[error("couldn't reach the API")]
    Network(#[source] reqwest::Error),
    /// The response wasn't valid JSON or didn't have the expected fields.
    #[error("unexpected response")]
    Decode(#[from] serde_json::Error),
    /// The callback's `state` doesn't match the pending sign-in.
    #[error("the state doesn't match this session")]
    StateMismatch,
    /// The player didn't sign in. The code is `access_denied` if they cancelled.
    #[error("sign-in failed: {0}")]
    SignIn(String),
    /// The `on_refresh` callback failed.
    #[error("couldn't save the tokens")]
    Save(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A setting or argument is missing or invalid.
    #[error("{0}")]
    Invalid(&'static str),
}

impl Error {
    pub(crate) fn api(status: u16, code: &str, message: impl Into<String>) -> Self {
        Self::Api {
            status,
            code: code.to_owned(),
            message: message.into(),
            resets_at: None,
        }
    }

    /// The API's error code, or `timeout`, `network_error`, `invalid_response`, `state_mismatch`,
    /// `save_failed` or `invalid_input` for errors from the client.
    pub fn code(&self) -> &str {
        match self {
            Self::Api { code, .. } | Self::SignIn(code) => code,
            Self::Timeout(_) => "timeout",
            Self::Network(_) => "network_error",
            Self::Decode(_) => "invalid_response",
            Self::StateMismatch => "state_mismatch",
            Self::Save(_) => "save_failed",
            Self::Invalid(_) => "invalid_input",
        }
    }

    /// HTTP status, if the API returned one.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }
}
