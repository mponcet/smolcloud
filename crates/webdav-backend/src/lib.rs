use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::any;
use bindings::Bindings;

use crate::webdav::WebdavPath;

mod config;
mod error;
mod http;
mod routes;
mod webdav;

async fn webdav_router<B>(state: State<B>, path: WebdavPath, req: Request) -> impl IntoResponse
where
    B: Bindings,
{
    match req.method().as_str() {
        "OPTIONS" => routes::options().await.into_response(),
        "GET" => routes::get(state, path, req).await.into_response(),
        // "HEAD" => routes::head(state, path, req).await.into_response(),
        // "POST" => routes::post(state, path, req).await.into_response(),
        // "PUT" => routes::put(state, path, req).await.into_response(),
        // "DELETE" => routes::delete(state, path, req).await.into_response(),
        // "TRACE" => routes::trace(state, path, req).await.into_response(),
        "PROPFIND" => routes::propfind(state, path, req).await.into_response(),
        // "PROPPATCH" => routes::proppatch(state, path, req).await.into_response(),
        // "MKCOL" => routes::mkcol(state, path, req).await.into_response(),
        // "COPY" => routes::copy(state, path, req).await.into_response(),
        // "MOVE" => routes::r#move(state, path, req).await.into_response(),
        // "LOCK" => routes::lock(state, path, req).await.into_response(),
        // "UNLOCK" => routes::unlock(state, path, req).await.into_response(),
        _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
    }
}

pub fn router<B>(bindings: B) -> Router
where
    B: Bindings,
{
    Router::new()
        .route("/", any(webdav_router::<B>))
        .route("/{*path}", any(webdav_router::<B>))
        .with_state(bindings)
}
