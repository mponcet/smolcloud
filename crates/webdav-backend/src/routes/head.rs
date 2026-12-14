use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::Bindings;

use crate::config;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn head<B>(
    State(bindings): State<B>,
    path: WebdavPath,
    _req: Request,
) -> impl IntoResponse
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    match path.kind(&bucket).await {
        Ok(ResourceKind::File { .. }) | Ok(ResourceKind::Collection { .. }) => Response::builder()
            .status(StatusCode::OK)
            .body(Body::empty())
            .unwrap(),
        Ok(ResourceKind::NotFound) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!(error = ?e, "webdav internal error");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
