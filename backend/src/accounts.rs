//! Akun, password, dan sesi login.

use crate::error::{AppError, Result};
use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

pub const SESSION_DAYS: u32 = 30;
/// Akun pertama selalu memakai id ini, jadi dua orang tidak bisa membuatnya bersamaan.
const FIRST_USER: u64 = 1;
const MIN_PASSWORD: usize = 8;
const MAX_PASSWORD: usize = 200;

/// Setelah gagal sebanyak ini, percobaan berikutnya untuk nama yang sama harus menunggu.
const MAX_FAILURES: u32 = 5;
const COOLDOWN: Duration = Duration::from_secs(30);
/// Menghitung hash password butuh banyak memori, jadi jumlah yang bersamaan dibatasi.
const MAX_HASHING: usize = 4;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub admin: bool,
}

#[derive(Clone)]
pub struct Accounts {
    pool: MySqlPool,
    failures: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
    hashing: Arc<Semaphore>,
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(bytes)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn token_hash(token: &str) -> String {
    hex(&Sha256::digest(token))
}

/// Password acak 12 huruf, tanpa huruf yang mudah tertukar seperti l dan 1.
fn random_password() -> Result<String> {
    const LETTERS: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz23456789A";
    Ok(random::<12>()?.iter().map(|byte| char::from(LETTERS[usize::from(byte % 32)])).collect())
}

fn clean_name(name: &str) -> Result<String> {
    let name = name.trim().to_lowercase();
    let allowed = |c: char| c.is_ascii_alphanumeric() || ".-_".contains(c);
    if (3..=40).contains(&name.len()) && name.chars().all(allowed) {
        Ok(name)
    } else {
        Err(AppError::Invalid("Nama akun 3–40 karakter: huruf, angka, titik, atau garis.".into()))
    }
}

fn check_password(password: &str) -> Result<()> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(AppError::Invalid(format!("Password minimal {MIN_PASSWORD} karakter.")));
    }
    if password.len() > MAX_PASSWORD {
        return Err(AppError::Invalid("Password terlalu panjang.".into()));
    }
    Ok(())
}

fn hash(password: &str) -> Result<String> {
    let hashed: PasswordHash =
        Argon2::default().hash_password(password.as_bytes()).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(hashed.to_string())
}

/// Dipakai saat nama akunnya tidak ada, supaya lama jawabannya tidak membocorkan hal itu.
static NOBODY: LazyLock<Option<String>> = LazyLock::new(|| hash("bukan akun siapa pun").ok());

fn matches(password: &str, hashed: Option<&str>) -> bool {
    let Some(target) = hashed.or(NOBODY.as_deref()) else { return false };
    Argon2::default().verify_password(password.as_bytes(), target).is_ok() && hashed.is_some()
}

impl Accounts {
    pub fn new(pool: MySqlPool) -> Self {
        Accounts { pool, failures: Arc::default(), hashing: Arc::new(Semaphore::new(MAX_HASHING)) }
    }

    async fn hashing<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
        let _permit = self.hashing.acquire().await.map_err(|e| AppError::Internal(e.to_string()))?;
        tokio::task::spawn_blocking(work).await.map_err(|e| AppError::Internal(e.to_string()))
    }

    /// Belum ada akun sama sekali.
    pub async fn is_empty(&self) -> Result<bool> {
        let found: Option<(u64,)> = sqlx::query_as("SELECT id FROM users LIMIT 1").fetch_optional(&self.pool).await?;
        Ok(found.is_none())
    }

    /// Buat akun pertama sebagai admin. Data dari sebelum ada login jadi miliknya.
    pub async fn setup(&self, name: &str, password: String) -> Result<User> {
        let name = clean_name(name)?;
        check_password(&password)?;
        let taken = || AppError::Invalid("Akun pertama sudah dibuat. Silakan masuk.".into());
        if !self.is_empty().await? {
            return Err(taken());
        }
        let hashed = self.hashing(move || hash(&password)).await??;
        let mut tx = self.pool.begin().await?;
        sqlx::query("INSERT INTO users (id, name, password_hash, is_admin) VALUES (?, ?, ?, TRUE)")
            .bind(FIRST_USER)
            .bind(&name)
            .bind(hashed)
            .execute(&mut *tx)
            .await
            .map_err(|e| if is_duplicate(&e) { taken() } else { e.into() })?;
        for query in [
            "UPDATE uploads SET user_id = ? WHERE user_id IS NULL",
            "UPDATE segments SET user_id = ? WHERE user_id IS NULL",
        ] {
            sqlx::query(query).bind(FIRST_USER).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(User { id: FIRST_USER, name, admin: true })
    }

    fn waiting(&self, name: &str) -> bool {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        failures.retain(|_, (_, last)| last.elapsed() < COOLDOWN);
        failures.get(name).is_some_and(|(count, _)| *count >= MAX_FAILURES)
    }

    fn record(&self, name: &str, success: bool) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        if success {
            failures.remove(name);
        } else {
            let entry = failures.entry(name.to_owned()).or_insert((0, Instant::now()));
            *entry = (entry.0 + 1, Instant::now());
        }
    }

    async fn verify(&self, name: &str, password: String) -> Result<Option<User>> {
        if self.waiting(name) {
            return Err(AppError::TooMany);
        }
        let found: Option<(u64, String, bool)> =
            sqlx::query_as("SELECT id, password_hash, is_admin FROM users WHERE name = ?")
                .bind(name)
                .fetch_optional(&self.pool)
                .await?;
        let (user, hashed) = match found {
            Some((id, hashed, admin)) => (Some(User { id, name: name.to_owned(), admin }), Some(hashed)),
            None => (None, None),
        };
        // Dicatat sebagai gagal dulu, supaya percobaan yang bersamaan tidak lolos dari batas.
        self.record(name, false);
        let right =
            password.len() <= MAX_PASSWORD && self.hashing(move || matches(&password, hashed.as_deref())).await?;
        if right {
            self.record(name, true);
        }
        Ok(user.filter(|_| right))
    }

    pub async fn login(&self, name: &str, password: String) -> Result<User> {
        let name: String = name.trim().to_lowercase().chars().take(40).collect();
        self.verify(&name, password).await?.ok_or_else(|| AppError::Invalid("Nama atau password salah.".into()))
    }

    /// Token acak untuk cookie.
    pub async fn open_session(&self, user: u64) -> Result<String> {
        let token = hex(&random::<32>()?);
        sqlx::query("DELETE FROM sessions WHERE expires_at < CURRENT_TIMESTAMP").execute(&self.pool).await?;
        sqlx::query(
            "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, CURRENT_TIMESTAMP + INTERVAL ? DAY)",
        )
        .bind(token_hash(&token))
        .bind(user)
        .bind(SESSION_DAYS)
        .execute(&self.pool)
        .await?;
        Ok(token)
    }

    pub async fn session(&self, token: &str) -> Result<Option<User>> {
        let found: Option<(u64, String, bool)> = sqlx::query_as(
            "SELECT u.id, u.name, u.is_admin FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND s.expires_at > CURRENT_TIMESTAMP",
        )
        .bind(token_hash(token))
        .fetch_optional(&self.pool)
        .await?;
        Ok(found.map(|(id, name, admin)| User { id, name, admin }))
    }

    pub async fn close_session(&self, token: &str) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?").bind(token_hash(token)).execute(&self.pool).await?;
        Ok(())
    }

    /// Mengganti password mengeluarkan akun ini dari semua perangkat.
    async fn set_password(&self, user: u64, password: String) -> Result<()> {
        let hashed = self.hashing(move || hash(&password)).await??;
        let mut tx = self.pool.begin().await?;
        let changed = sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(hashed)
            .bind(user)
            .execute(&mut *tx)
            .await?;
        if changed.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }
        sqlx::query("DELETE FROM sessions WHERE user_id = ?").bind(user).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn change_password(&self, user: &User, current: String, next: String) -> Result<()> {
        check_password(&next)?;
        if self.verify(&user.name, current).await?.is_none() {
            return Err(AppError::Invalid("Password sekarang salah.".into()));
        }
        self.set_password(user.id, next).await
    }

    pub async fn users(&self) -> Result<Vec<User>> {
        let rows: Vec<(u64, String, bool)> =
            sqlx::query_as("SELECT id, name, is_admin FROM users ORDER BY id").fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|(id, name, admin)| User { id, name, admin }).collect())
    }

    /// Password acaknya hanya dikembalikan sekali, untuk diberikan ke pemilik akun.
    pub async fn add_user(&self, name: &str) -> Result<String> {
        let name = clean_name(name)?;
        let password = random_password()?;
        let for_hash = password.clone();
        let hashed = self.hashing(move || hash(&for_hash)).await??;
        sqlx::query("INSERT INTO users (name, password_hash, is_admin) VALUES (?, ?, FALSE)")
            .bind(&name)
            .bind(hashed)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                if is_duplicate(&e) { AppError::Invalid(format!("Akun “{name}” sudah ada.")) } else { e.into() }
            })?;
        Ok(password)
    }

    pub async fn reset_password(&self, user: u64) -> Result<String> {
        let password = random_password()?;
        self.set_password(user, password.clone()).await?;
        Ok(password)
    }

    /// File dan segmen miliknya ikut terhapus.
    pub async fn remove_user(&self, user: u64) -> Result<()> {
        let removed =
            sqlx::query("DELETE FROM users WHERE id = ? AND NOT is_admin").bind(user).execute(&self.pool).await?;
        if removed.rows_affected() == 0 { Err(AppError::NotFound) } else { Ok(()) }
    }
}

fn is_duplicate(error: &sqlx::Error) -> bool {
    error.as_database_error().is_some_and(|e| e.is_unique_violation())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_dicek_lewat_hash() {
        let hashed = hash("rahasia-123").unwrap();
        assert!(hashed.starts_with("$argon2id$") && !hashed.contains("rahasia"));
        assert!(matches("rahasia-123", Some(&hashed)));
        assert!(!matches("rahasia-124", Some(&hashed)));
        assert!(!matches("bukan akun siapa pun", None));
    }

    #[test]
    fn nama_akun_dirapikan() {
        assert_eq!(clean_name(" Budi.S ").unwrap(), "budi.s");
        for name in ["ab", "nama panjang", "bùdi", &"a".repeat(41)] {
            assert!(clean_name(name).is_err(), "{name}");
        }
    }

    #[test]
    fn password_acak_cukup_kuat() {
        let (a, b) = (random_password().unwrap(), random_password().unwrap());
        assert!(a != b && a.len() == 12);
        assert!(check_password(&a).is_ok() && check_password("1234567").is_err());
    }
}
