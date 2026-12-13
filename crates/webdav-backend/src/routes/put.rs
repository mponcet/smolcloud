use axum::RequestExt;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket, BucketPutOptionsBuilder};

use crate::config;
use crate::error::WebdavError;
use crate::webdav::WebdavPath;

pub async fn put<B>(
    bindings: State<B>,
    path: WebdavPath,
    req: Request,
) -> Result<Response, WebdavError>
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    let folder = path.folder();
    if folder.is_root()
        || bucket
            .head(&folder.prefix())
            .await
            .is_ok_and(|v| v.is_some())
    {
        let body = req
            .extract::<Bytes, _>()
            .await
            .map_err(|_| WebdavError::Internal)?;
        bucket.put(path.key(), &body).execute().await?;

        Ok(StatusCode::OK.into_response())
    } else {
        Err(WebdavError::Conflict)
    }
}
