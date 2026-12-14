use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use bindings::{Bindings, Bucket};

use crate::config;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn delete<B>(bindings: State<B>, path: WebdavPath, _req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    match path.kind(&bucket).await {
        Ok(ResourceKind::File { .. }) => match bucket.delete(path.key()).await {
            Ok(_) => StatusCode::OK,
            Err(e) => {
                tracing::error!(error = ?e, "webdav internal error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        },
        Ok(ResourceKind::Collection { .. }) => StatusCode::NOT_IMPLEMENTED,
        Ok(ResourceKind::NotFound) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!(error = ?e, "webdav internal error");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
