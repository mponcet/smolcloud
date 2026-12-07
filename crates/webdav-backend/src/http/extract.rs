use std::borrow::Cow;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use bindings::Bindings;
use percent_encoding::percent_decode;

use crate::error::WebdavError;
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
    type Rejection = WebdavError;

    async fn from_request_parts(parts: &mut Parts, _bindings: &B) -> Result<Self, Self::Rejection> {
        let path = parts.uri.path();
        let path = if path == "/" {
            Cow::Borrowed("/")
        } else {
            Cow::Owned(
                percent_decode(path.as_bytes())
                    .decode_utf8()
                    .map_err(|_| WebdavError::Encoding)?
                    .into_owned(),
            )
        };

        Ok(WebdavPath::new(path))
    }
}
