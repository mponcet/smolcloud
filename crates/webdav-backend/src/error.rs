use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

#[derive(Error, Debug)]
#[error("webdav error")]
pub enum WebdavError {
    #[error("path not found:")]
    NotFound,
    #[error("wrong encoding")]
    Encoding,
    #[error("method not implemented")]
    Unimplemented,
    #[error("internal server error")]
    Internal,
}

impl IntoResponse for WebdavError {
    fn into_response(self) -> Response {
        match self {
            WebdavError::NotFound => StatusCode::NOT_FOUND,
            WebdavError::Encoding => StatusCode::UNPROCESSABLE_ENTITY,
            WebdavError::Unimplemented => StatusCode::NOT_IMPLEMENTED,
            WebdavError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
        .into_response()
    }
}
