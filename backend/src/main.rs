mod accounts;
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
mod server;
mod store;

use server::Server;
use sqlx::mysql::MySqlPoolOptions;
use std::env;
use std::path::Path;
use tokio::net::{TcpListener, lookup_host};

/// Hanya bisa dibuka dari komputer ini.
const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";
/// Hasil `npm run build`, dilihat dari folder backend.
const DEFAULT_WEB: &str = "../frontend/dist";

const NO_ACCOUNT: &str = "Belum ada akun, jadi aplikasi ini belum boleh dibuka ke jaringan. \
    Jalankan dulu tanpa BIND_ADDRESS, buka dari komputer ini, lalu buat akun pertama.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL belum diisi. Lihat .env.example.")?;
    let pool = MySqlPoolOptions::new().max_connections(8).connect(&url).await?;
    sqlx::migrate!().run(&pool).await?;
    let secure = env::var("COOKIE_SECURE").is_ok_and(|value| value == "1");
    let server = Server::new(pool, secure);

    // `cargo run --release -- atur-ulang-password NAMA`, untuk admin yang lupa password.
    let arguments: Vec<String> = env::args().skip(1).collect();
    if let [command, name] = arguments.as_slice()
        && command == "atur-ulang-password"
    {
        let users = server.accounts.users().await.map_err(|e| format!("{e:?}"))?;
        let user = users.iter().find(|u| u.name == name.to_lowercase()).ok_or("Akun itu tidak ada.")?;
        let password = server.accounts.reset_password(user.id).await.map_err(|e| format!("{e:?}"))?;
        println!("Password baru untuk {}: {password}", user.name);
        return Ok(());
    }

    let address = env::var("BIND_ADDRESS").unwrap_or_else(|_| DEFAULT_ADDRESS.into());
    let public = lookup_host(&address).await?.any(|a| !a.ip().is_loopback());
    if public && server.accounts.is_empty().await.map_err(|e| format!("{e:?}"))? {
        return Err(NO_ACCOUNT.into());
    }
    let listener = TcpListener::bind(&address).await?;
    let web = env::var("WEB_DIR").unwrap_or_else(|_| DEFAULT_WEB.into());
    let web = Some(Path::new(&web)).filter(|folder| folder.join("index.html").is_file());
    println!("Backend siap di http://{}", listener.local_addr()?);
    if web.is_none() {
        println!("Tampilan belum di-build, jadi alamat itu hanya melayani API. Lihat README.");
    }
    axum::serve(listener, server::router(server, web)).await?;
    Ok(())
}
