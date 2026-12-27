use axum::{Router, routing::get};

pub fn build_app() -> Router {
    Router::new().route("/health/live", get(live))
}

async fn live() -> &'static str {
    "ok"
}
