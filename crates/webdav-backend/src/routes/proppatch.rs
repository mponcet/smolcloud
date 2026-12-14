//! PROPPATCH handler (RFC 4918 §7.4) — not implemented yet.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use bindings::Bindings;

pub async fn proppatch<B>(_state: State<B>, _path: String, _req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    StatusCode::NOT_IMPLEMENTED
}
