#![doc = include_str!("../README.md")]

mod client;
mod error;
mod http;
mod paginator;
mod resources;
mod sign_in;
pub mod types;

pub use client::{Avero, AveroBuilder};
pub use error::Error;
pub use http::RateLimits;
pub use paginator::{Page, Paginator};
pub use resources::*;
pub use sign_in::{
    CallbackParams, PendingSignIn, Scope, SignIn, SignInBuilder, SignedInPlayer, Tokens,
};
