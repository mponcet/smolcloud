use std::borrow::Cow;

use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use bindings::Bindings;
use percent_encoding::percent_decode;

use crate::webdav::WebdavPath;

// https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-keys.html#object-key-guidelines
// const S3_SAFE_CHRS: &AsciiSet = &NON_ALPHANUMERIC
//     .add(b'!')
//     .add(b'-')
//     .add(b'_')
//     .add(b'.')
//     .add(b'*')
//     .add(b'\'')
//     .add(b'(')
//     .add(b')');

impl<B> FromRequestParts<B> for WebdavPath
where
    B: Bindings,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _bindings: &B) -> Result<Self, Self::Rejection> {
        let path = parts.uri.path();
        let path = if path == "/" {
            Cow::Borrowed("/")
        } else {
            let Ok(path) = percent_decode(path.as_bytes()).decode_utf8() else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            Cow::Owned(path.into_owned())
        };

        Ok(WebdavPath::new(path))
    }
}
