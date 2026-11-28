//! MOVE handler (RFC 4918 §7.6) — not implemented yet.

use axum::body::Body;
use axum::extract::{Request, State};
use axum::response::Response;

use bindings::Bindings;

use crate::error::WebdavError;

pub async fn r#move<B>(
    _state: State<B>,
    _path: String,
    _req: Request,
) -> Result<Response<Body>, WebdavError>
where
    B: Bindings,
{
    Err(WebdavError::Unimplemented)
}
