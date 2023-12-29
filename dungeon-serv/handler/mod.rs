use axum::response::{IntoResponse, Response};
use axum::{extract::Json, http::StatusCode};
use serde::Serialize;

pub use account::*;
pub use status::*;
pub use websocket::*;

mod account;
mod status;
mod websocket;

/// Common fallback method.
pub async fn fallback() -> Result<()> {
    Err(Error::new("not found").status(StatusCode::NOT_FOUND))
}

/// The error type for [`axum::handler`] operations.
/// Constructable from [`anyhow::Error`] and convertable into [`Response`].
#[derive(Debug, Clone, Serialize)]
pub struct Error {
    reason: String,
    #[serde(skip_serializing)]
    status: StatusCode,
}

/// A specialized [`Result`] type for [`axum::handler`] operations.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Creates the [`Error`] from the given reason.
    pub fn new(reason: impl AsRef<str>) -> Self {
        Self {
            reason: reason.as_ref().to_string(),
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Replaces the default [`StatusCode`].
    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }
}

impl<E: Into<anyhow::Error>> From<E> for Error {
    fn from(inner: E) -> Self {
        Self::new(inner.into().to_string())
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}
