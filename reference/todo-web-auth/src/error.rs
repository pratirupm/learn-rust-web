use askama::Template;
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
    #[error("not found")]
    NotFound,
    #[error("unauthorized")]
    Unauthorized,
    #[error("invalid csrf token")]
    Csrf,
    #[error("too many attempts")]
    RateLimited,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized => {
                return (
                    StatusCode::SEE_OTHER,
                    [
                        (header::LOCATION, "/login"),
                        (header::CACHE_CONTROL, "no-store"),
                    ],
                )
                    .into_response();
            }
            Self::Db(error) => {
                tracing::error!(%error, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::Template(error) => {
                tracing::error!(%error, "template error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::Internal(error) => {
                tracing::error!(%error, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::NotFound => (StatusCode::NOT_FOUND, "not found"),
            Self::Csrf => (StatusCode::FORBIDDEN, "invalid csrf token"),
            Self::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "too many attempts, try again later",
            ),
        };

        (status, message).into_response()
    }
}

pub fn html<T: Template>(template: &T) -> Result<Html<String>, AppError> {
    template.render().map(Html).map_err(AppError::Template)
}
