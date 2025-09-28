use axum::{http::StatusCode, response::IntoResponse};
use std::fmt::{Debug, Display};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Database error")]
    Database(#[from] crate::db::Error),
    #[error("Error: {0}")]
    Other(#[from] anyhow::Error),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        match self {
            Error::Database(crate::db::Error::NoRecordFound) => {
                StatusCode::NOT_FOUND.into_response()
            }
            Error::Database(crate::db::Error::ValidationError(e)) => {
                validation_error(e).into_response()
            }
            Error::Database(crate::db::Error::DbError(e)) => internal_error(e).into_response(),
            Error::Other(e) => internal_error(e).into_response(),
        }
    }
}

/// Helper function to create an internal error response while
/// taking care to log the error itself.
fn internal_error<E>(e: E) -> StatusCode
where
    // Some "error-like" types (e.g. `anyhow::Error`) don't implement the error trait, therefore
    // we "downgrade" to simply requiring `Debug` and `Display`, the traits
    // we actually need for logging purposes.
    E: Debug + Display,
{
    tracing::error!(err.msg = %e, err.details = ?e, "Internal server error");
    // We don't want to leak internal implementation details to the client
    // via the error response, so we just return an opaque internal server.
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Helper function to create an unprocessable entity error response while
/// taking care to log the error itself.
fn validation_error(e: validator::ValidationErrors) -> (StatusCode, String) {
    tracing::info!(err.msg = %e, err.details = ?e, "Validation failed");
    (StatusCode::UNPROCESSABLE_ENTITY, e.to_string())
}
