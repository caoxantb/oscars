use std::{env, error::Error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let database_url = env::var("DATABASE_URL")?;
    let pool = camera::db::connect(&database_url).await?;
    camera::db::run_migrations(&pool).await?;

    println!("Camera migrations applied.");
    Ok(())
}
