use crate::config;
use crate::error::WebdavError;
use crate::webdav::WebdavPath;
use bindings::{Bindings, Bucket, BucketGetOptionsBuilder};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;

pub async fn get<B>(
    State(bindings): State<B>,
    path: WebdavPath,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    let body = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured")
        .get(path.as_ref())
        .execute()
        .await
        .map_err(|e| {
            tracing::error!("{e}");
            WebdavError::Internal
        })?
        .ok_or(WebdavError::NotFound)?
        .body
        .map_or_default(Body::from);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/octet-stream")
        .body(body)
        .unwrap())
}
