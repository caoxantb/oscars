use axum::{Router, routing::get};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .with_state(state)
}

async fn live() -> &'static str {
    "ok"
}
