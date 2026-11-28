use axum::body::Body;
use axum::http::header::ALLOW;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

pub async fn options() -> impl IntoResponse {
    Response::builder()
        .status(StatusCode::OK)
        .header(ALLOW, HeaderValue::from_static("GET, HEAD, OPTIONS, POST, PUT, DELETE, TRACE, PROPFIND, PROPPATCH, MKCOL, COPY, MOVE, LOCK, UNLOCK"))
        .header("DAV", "1")
        .body(Body::empty())
        .unwrap()
}
