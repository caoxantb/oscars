use axum::{
    body::to_bytes,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn live_endpoint_returns_ok() {
    let config = camera::config::AppConfig::from_values(Vec::<(String, String)>::new())
        .expect("default configuration should be valid");
    let response = camera::build_app(camera::AppState::new(config))
        .oneshot(
            Request::builder()
                .uri("/health/live")
                .body(axum::body::Body::empty())
                .expect("request should be valid"),
        )
        .await
        .expect("router should return a response");

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), 1024)
        .await
        .expect("response body should be readable");
    assert_eq!(&body[..], b"ok");
}
