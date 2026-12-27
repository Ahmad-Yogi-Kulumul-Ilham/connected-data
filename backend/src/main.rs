mod analysis;
mod api;
#[cfg(test)]
mod api_tests;
mod cell;
mod dataset;
mod dates;
mod error;
mod export;
mod filter;
mod graph;
mod measure;
mod merge;
mod numbers;
mod parse;
mod period;
mod places;
mod sample;
mod store;

use sqlx::mysql::MySqlPoolOptions;
use std::env;
use tokio::net::TcpListener;

/// Hanya bisa dibuka dari komputer ini. Aplikasi belum punya login, jadi jangan dibuka ke jaringan.
const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL belum diisi. Lihat .env.example.")?;
    let pool = MySqlPoolOptions::new().max_connections(8).connect(&url).await?;
    sqlx::migrate!().run(&pool).await?;

    let address = env::var("BIND_ADDRESS").unwrap_or_else(|_| DEFAULT_ADDRESS.into());
    let listener = TcpListener::bind(&address).await?;
    println!("Backend siap di http://{}", listener.local_addr()?);
    axum::serve(listener, api::router(store::Store::new(pool))).await?;
    Ok(())
}
