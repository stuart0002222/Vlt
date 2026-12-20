use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

/// Any failure inside a handler. Logged in full, shown to the browser as a plain 500.
pub struct AppError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!(error = ?self.0, "request failed");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html("<h1>Something went wrong</h1><p>Check the container logs for details.</p>"),
        )
            .into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
