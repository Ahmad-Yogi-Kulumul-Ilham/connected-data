mod cell;
mod dataset;
mod dates;
mod error;
mod filter;
mod graph;
mod measure;
mod numbers;
mod parse;
mod sample;
mod store;

use sqlx::mysql::MySqlPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL belum diisi. Lihat .env.example.")?;
    let pool = MySqlPoolOptions::new().max_connections(8).connect(&url).await?;
    sqlx::migrate!().run(&pool).await?;
    println!("Database siap.");
    Ok(())
}
