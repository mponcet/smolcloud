use axum::body::Body;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bindings::{Bindings, Bucket, BucketGetOptionsBuilder, BucketObject, BucketObjectBody};

use crate::config;
use crate::webdav::{ResourceKind, WebdavPath};

pub async fn get<B>(State(bindings): State<B>, path: WebdavPath) -> impl IntoResponse
where
    B: Bindings,
{
    let bucket = bindings
        .bucket(config::BUCKET_NAME)
        .expect("bucket binding must be configured");

    match path.kind(&bucket).await {
        Ok(ResourceKind::File { key, .. }) => {
            let object = match bucket.get(&key).execute().await {
                Ok(object) => object,
                Err(e) => {
                    tracing::error!(error = ?e, "webdav internal error");
                    return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                }
            };

            match object {
                Some(object) => {
                    let body = match object.body() {
                        Some(body) => match body.bytes().await {
                            Some(bytes) => Body::from(bytes),
                            None => Body::empty(),
                        },
                        None => Body::empty(),
                    };

                    Response::builder()
                        .status(StatusCode::OK)
                        .header("Content-Type", "application/octet-stream")
                        .body(body)
                        .unwrap()
                }
                None => StatusCode::NOT_FOUND.into_response(),
            }
        }
        Ok(ResourceKind::Collection { .. }) if path.as_str().ends_with('/') => {
            StatusCode::OK.into_response()
        }
        Ok(ResourceKind::Collection { .. }) => Response::builder()
            .status(StatusCode::MOVED_PERMANENTLY)
            .header("Location", format!("{}/", path.as_str()))
            .body(Body::empty())
            .unwrap(),

        Ok(ResourceKind::NotFound) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!(error = ?e, "webdav internal error");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
