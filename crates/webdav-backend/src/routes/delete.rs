use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket};

use crate::config;
use crate::error::WebdavError;
use crate::webdav::WebdavPath;

pub async fn delete<B>(
    bindings: State<B>,
    path: WebdavPath,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    bucket.delete(path.key()).await?;

    Ok(StatusCode::OK.into_response())
}
