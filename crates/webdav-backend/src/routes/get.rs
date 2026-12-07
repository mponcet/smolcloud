use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket, BucketGetOptionsBuilder};

use crate::config;
use crate::error::WebdavError;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn get<B>(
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

    let object = bucket
        .get(path.key())
        .execute()
        .await
        .inspect_err(|e| tracing::error!(error = ?e, "webdav internal error"))?;

    if let Some(object) = object {
        Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "application/octet-stream")
            .body(object.body.map_or_default(Body::from))
            .unwrap())
    } else {
        match path
            .kind(&bucket)
            .await
            .inspect_err(|e| tracing::error!(error = ?e, "webdav internal error"))?
        {
            ResourceKind::File { .. } => unreachable!("handled by the fast path"),
            ResourceKind::Collection { .. } if path.as_str().ends_with('/') => {
                Ok(StatusCode::OK.into_response())
            }
            ResourceKind::Collection { .. } => Ok(Response::builder()
                .status(StatusCode::MOVED_PERMANENTLY)
                .header("Location", format!("{}/", path.as_str()))
                .body(Body::empty())
                .unwrap()),

            ResourceKind::NotFound => Ok(StatusCode::NOT_FOUND.into_response()),
        }
    }
}
