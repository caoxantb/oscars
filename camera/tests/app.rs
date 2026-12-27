use axum::{
    body::to_bytes,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn live_endpoint_returns_ok() {
    let response = camera::build_app()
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
