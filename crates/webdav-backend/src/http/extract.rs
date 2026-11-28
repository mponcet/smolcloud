use axum::{extract::FromRequestParts, http::request::Parts};
use bindings::Bindings;
use percent_encoding::percent_decode;

use std::borrow::Cow;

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

        if path == "/" {
            Ok(WebdavPath(Cow::from("/")))
        } else {
            let path = percent_decode(path.as_bytes())
                .decode_utf8()
                .map_err(|_| WebdavError::Encoding)?
                .split_inclusive('/')
                .filter(|&s| s != "/")
                .collect::<String>();

            Ok(WebdavPath(path.into()))
        }
    }
}
