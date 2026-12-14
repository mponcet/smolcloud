//! TRACE handler — not implemented yet.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use bindings::Bindings;

pub async fn trace<B>(_state: State<B>, _path: String, _req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    StatusCode::NOT_IMPLEMENTED
}
