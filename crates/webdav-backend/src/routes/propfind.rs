//! PROPFIND handler (RFC 4918 §9.1) — not implemented yet.

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;

use bindings::{Bindings, Bucket, BucketListOptionsBuilder};
use time::UtcDateTime;

use crate::config;
use crate::error::WebdavError;
use crate::webdav::WebdavPath;

pub async fn propfind<B>(
    bindings: State<B>,
    path: WebdavPath,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    // path is file or directory
    let files = if path.is_root() {
        let list = bindings
            .bucket(config::BUCKET_NAME)
            .expect("bucket binding must be configured")
            .list()
            .include_custom_metadata()
            .delimiter("/")
            .execute()
            .await
            .map_err(|e| {
                tracing::error!("{e}");
                WebdavError::Internal
            })?;

        list.iter()
            .map(|object| {
                tracing::debug!("{}", object.key);
                let resourcetype = if object.key.ends_with('/') {
                    "<D:collection/>"
                } else {
                    ""
                };
                let content_length = object.size.unwrap_or(0);
                let last_modified = object
                    .modified_at
                    .and_then(|ts| UtcDateTime::from_unix_timestamp(ts).ok())
                    .and_then(|dt| Some("".to_string()))
                    .unwrap_or_default();
                format!(
                    r#"<D:response>
  <D:href>/{}</D:href>
  <D:propstat>
    <D:prop>
      <D:resourcetype>{}</D:resourcetype>
      <D:getcontentlength>{}</D:getcontentlength>
      <D:getlastmodified>{}</D:getlastmodified>
    </D:prop>
    <D:status>HTTP/1.1 200 OK</D:status>
  </D:propstat>
</D:response>"#,
                    object.key, resourcetype, content_length, last_modified
                )
            })
            .collect::<String>()
    } else {
        "".to_string()
    };

    let body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<D:multistatus xmlns:D="DAV:">
  <!-- The root collection itself -->
  <D:response>
    <D:href>/</D:href>
    <D:propstat>
      <D:prop>
        <D:resourcetype>
          <D:collection/>
        </D:resourcetype>
      </D:prop>
      <D:status>HTTP/1.1 200 OK</D:status>
    </D:propstat>
  </D:response>
  <!-- The single file -->
{files}
</D:multistatus>"#
    );

    Ok(Response::builder()
        .status(StatusCode::MULTI_STATUS)
        .header("Content-Type", "application/xml; charset=utf-8")
        .body(Body::from(body))
        .unwrap())
}
