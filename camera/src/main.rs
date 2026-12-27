use std::error::Error;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!(
        "{} service listening on {}",
        camera::SERVICE_NAME,
        listener.local_addr()?
    );
    axum::serve(listener, camera::app::build_app()).await?;
    Ok(())
}
