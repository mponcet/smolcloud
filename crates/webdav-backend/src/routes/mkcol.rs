use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use bindings::{Bindings, Bucket, BucketPutOptionsBuilder};

use crate::config;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn mkcol<B>(bindings: State<B>, path: WebdavPath, _req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    if !path.is_collection() {
        return StatusCode::FORBIDDEN;
    }

    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    match path.parent_collection().kind(&bucket).await {
        Ok(ResourceKind::Collection { .. }) => {}
        Ok(_) | Err(_) => return StatusCode::CONFLICT,
    }

    let kind = match path.kind(&bucket).await {
        Ok(kind) => kind,
        Err(e) => {
            tracing::error!(error = ?e, "webdav internal error");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    };

    match kind {
        ResourceKind::File { .. } | ResourceKind::Collection { .. } => StatusCode::CONFLICT,
        ResourceKind::NotFound => match bucket.put(path.prefix().as_str(), &[]).execute().await {
            Ok(_) => StatusCode::CREATED,
            Err(e) => {
                tracing::error!(error = ?e, "webdav internal error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        },
    }
}
