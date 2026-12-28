use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), camera::error::CameraError> {
    let config = camera::config::AppConfig::from_environment()?;
    camera::telemetry::init()?;
    let listener = TcpListener::bind(config.bind_address).await?;
    println!(
        "{} service listening on {}",
        camera::SERVICE_NAME,
        listener.local_addr()?
    );
    axum::serve(
        listener,
        camera::app::build_app(camera::AppState::new(config)),
    )
    .with_graceful_shutdown(camera::shutdown::wait_for_shutdown_signal())
    .await?;
    Ok(())
}
