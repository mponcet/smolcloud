//! PROPPATCH handler (RFC 4918 §7.4) — not implemented yet.

use axum::body::Body;
use axum::extract::{Request, State};
use axum::response::Response;

use bindings::Bindings;

use crate::error::WebdavError;

pub async fn proppatch<B>(
    _state: State<B>,
    _path: String,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    Err(WebdavError::Unimplemented)
}
