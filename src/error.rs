use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("internal server error")]
    Anyhow(#[from] anyhow::Error),

    #[error("authentication required")]
    Unauthorized,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Self::Anyhow(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response()
            }
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, self.to_string()).into_response(),
        }
    }
}
