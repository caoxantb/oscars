use std::error::Error;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = camera::config::AppConfig::from_environment()?;
    let listener = TcpListener::bind(config.bind_address).await?;
    println!(
        "{} service listening on {}",
        camera::SERVICE_NAME,
        listener.local_addr()?
    );
    axum::serve(listener, camera::app::build_app()).await?;
    Ok(())
}
