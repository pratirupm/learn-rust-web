use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error("not found")]
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Db(error) => {
                tracing::error!(%error, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::Template(error) => {
                tracing::error!(%error, "template error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::NotFound => (StatusCode::NOT_FOUND, "not found"),
        };

        (status, message).into_response()
    }
}

pub fn html<T: Template>(template: &T) -> Result<Html<String>, AppError> {
    template.render().map(Html).map_err(AppError::Template)
}
