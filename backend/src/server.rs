//! Menyatukan semua alamat, memeriksa login, dan menyajikan tampilan.

use crate::accounts::{Accounts, SESSION_DAYS, User};
use crate::api;
use crate::error::{AppError, Result};
use crate::store::{Database, Store};
use axum::extract::{DefaultBodyLimit, FromRequestParts, Path, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::path::Path as FilePath;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

const COOKIE: &str = "sesi";
const MAX_FORM: usize = 16 * 1024;

#[derive(Clone)]
pub struct Server {
    pub accounts: Accounts,
    database: Database,
    /// Cookie hanya dikirim lewat HTTPS.
    secure: bool,
}

impl Server {
    pub fn new(pool: MySqlPool, secure: bool) -> Self {
        Server { accounts: Accounts::new(pool.clone()), database: Database::new(pool), secure }
    }

    fn cookie(&self, token: &str, seconds: u32) -> [(HeaderName, String); 1] {
        let secure = if self.secure { "; Secure" } else { "" };
        [(
            header::SET_COOKIE,
            format!("{COOKIE}={token}; Path=/; Max-Age={seconds}; HttpOnly; SameSite=Strict{secure}"),
        )]
    }

    async fn open(&self, user: User) -> Result<Response> {
        let token = self.accounts.open_session(user.id).await?;
        Ok((self.cookie(&token, SESSION_DAYS * 86_400), Json(user)).into_response())
    }
}

fn token(headers: &HeaderMap) -> Option<&str> {
    let cookies = headers.get_all(header::COOKIE).iter().filter_map(|value| value.to_str().ok());
    cookies.flat_map(|value| value.split(';')).find_map(|pair| pair.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}

impl FromRequestParts<Server> for User {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, server: &Server) -> Result<Self> {
        let token = token(&parts.headers).ok_or(AppError::SignedOut)?;
        server.accounts.session(token).await?.ok_or(AppError::SignedOut)
    }
}

impl FromRequestParts<Server> for Store {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, server: &Server) -> Result<Self> {
        let user = User::from_request_parts(parts, server).await?;
        Ok(server.database.for_user(user.id))
    }
}

/// Bukti bahwa yang meminta adalah admin.
struct Admin;

impl FromRequestParts<Server> for Admin {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, server: &Server) -> Result<Self> {
        let user = User::from_request_parts(parts, server).await?;
        if user.admin { Ok(Admin) } else { Err(AppError::Forbidden) }
    }
}

fn is_foreign(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|value: &HeaderValue| value.to_str().ok());
    match (text(header::ORIGIN), text(header::HOST)) {
        (Some(origin), Some(host)) => origin.split_once("://").is_none_or(|(_, from)| from != host),
        (Some(_), None) => true,
        (None, _) => false,
    }
}

/// Tolak perubahan yang dikirim dari halaman situs lain.
async fn same_origin(request: Request, next: Next) -> Response {
    if is_foreign(request.headers()) && ![Method::GET, Method::HEAD].contains(request.method()) {
        return AppError::Forbidden.into_response();
    }
    next.run(request).await
}

/// `web` adalah folder hasil `npm run build`; tanpa itu hanya API yang disajikan.
pub fn router(server: Server, web: Option<&FilePath>) -> Router {
    let fixed = |name, value| SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value));
    let accounts = Router::new()
        .route("/api/session", get(session).delete(logout).post(login))
        .route("/api/setup", post(setup))
        .route("/api/password", put(change_password))
        .route("/api/users", get(users).post(add_user))
        .route("/api/users/{id}", delete(remove_user))
        .route("/api/users/{id}/password", post(reset_password))
        .layer(DefaultBodyLimit::max(MAX_FORM));
    let api = accounts.merge(api::routes()).layer(fixed(header::CACHE_CONTROL, "no-store"));
    let app = match web {
        Some(folder) => api.fallback_service(ServeDir::new(folder)),
        None => api,
    };
    app.layer(from_fn(same_origin))
        .layer(fixed(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(fixed(header::REFERRER_POLICY, "no-referrer"))
        .layer(fixed(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; frame-ancestors 'none'; \
             base-uri 'none'; form-action 'self'",
        ))
        .with_state(server)
}

#[derive(Serialize)]
struct SessionInfo {
    user: Option<User>,
    /// Belum ada akun, jadi yang ditampilkan adalah pembuatan akun pertama.
    setup: bool,
}

async fn session(State(server): State<Server>, headers: HeaderMap) -> Result<Json<SessionInfo>> {
    let user = match token(&headers) {
        Some(token) => server.accounts.session(token).await?,
        None => None,
    };
    let setup = user.is_none() && server.accounts.is_empty().await?;
    Ok(Json(SessionInfo { user, setup }))
}

#[derive(Deserialize)]
struct Credentials {
    name: String,
    password: String,
}

async fn setup(State(server): State<Server>, Json(input): Json<Credentials>) -> Result<Response> {
    let user = server.accounts.setup(&input.name, input.password).await?;
    server.open(user).await
}

async fn login(State(server): State<Server>, Json(input): Json<Credentials>) -> Result<Response> {
    let user = server.accounts.login(&input.name, input.password).await?;
    server.open(user).await
}

async fn logout(State(server): State<Server>, headers: HeaderMap) -> Result<Response> {
    if let Some(token) = token(&headers) {
        server.accounts.close_session(token).await?;
    }
    Ok((server.cookie("", 0), StatusCode::NO_CONTENT).into_response())
}

#[derive(Deserialize)]
struct PasswordInput {
    current: String,
    next: String,
}

/// Perangkat lain keluar, perangkat ini mendapat sesi baru.
async fn change_password(
    State(server): State<Server>,
    user: User,
    Json(input): Json<PasswordInput>,
) -> Result<Response> {
    server.accounts.change_password(&user, input.current, input.next).await?;
    server.open(user).await
}

async fn users(State(server): State<Server>, _: Admin) -> Result<Json<Vec<User>>> {
    server.accounts.users().await.map(Json)
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[derive(Serialize)]
struct NewPassword {
    password: String,
}

async fn add_user(State(server): State<Server>, _: Admin, Json(input): Json<NewUser>) -> Result<Json<NewPassword>> {
    Ok(Json(NewPassword { password: server.accounts.add_user(&input.name).await? }))
}

async fn reset_password(State(server): State<Server>, _: Admin, Path(id): Path<u64>) -> Result<Json<NewPassword>> {
    Ok(Json(NewPassword { password: server.accounts.reset_password(id).await? }))
}

async fn remove_user(State(server): State<Server>, _: Admin, Path(id): Path<u64>) -> Result<StatusCode> {
    server.accounts.remove_user(id).await.map(|()| StatusCode::NO_CONTENT)
}
