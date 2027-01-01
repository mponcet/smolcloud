use axum::RequestExt;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use bindings::{Bindings, Bucket, BucketPutOptionsBuilder};

use crate::config;
use crate::webdav::WebdavPath;

pub async fn put<B>(bindings: State<B>, path: WebdavPath, req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    let collection = path.collection();
    if collection.is_root()
        || bucket
            .head(&collection.prefix())
            .await
            .is_ok_and(|object| object.is_some())
    {
        let bytes = match req.extract::<Bytes, _>().await {
            Ok(bytes) => bytes,
            Err(e) => {
                tracing::error!(error = ?e, "failed extracting bytes");
                return StatusCode::INTERNAL_SERVER_ERROR;
            }
        };

        match bucket.put(path.key(), &bytes).execute().await {
            Ok(_) => StatusCode::CREATED,
            Err(e) => {
                tracing::error!(error = ?e, "webdav internal error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    } else {
        StatusCode::CONFLICT
    }
}
