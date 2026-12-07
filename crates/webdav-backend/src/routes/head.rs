use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::Bindings;

use crate::config;
use crate::error::WebdavError;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn head<B>(
    State(bindings): State<B>,
    path: WebdavPath,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    match path.kind(&bucket).await? {
        ResourceKind::File { .. } | ResourceKind::Collection { .. } => Ok(Response::builder()
            .status(StatusCode::OK)
            .body(Body::empty())
            .unwrap()),
        ResourceKind::NotFound => Ok(StatusCode::NOT_FOUND.into_response()),
    }
}
