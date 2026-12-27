//! Semua akses ke MySQL.

use crate::cell::{Cell, RawTable};
use crate::dataset::{ColumnType, Dataset};
use crate::error::{AppError, Result};
use crate::filter::Filters;
use crate::merge::is_source;
use crate::parse::Sheet;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::types::Json;
use sqlx::{MySqlPool, QueryBuilder};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Dataset yang baru dipakai disimpan di memori supaya filter terasa langsung.
const CACHED: usize = 4;
const INSERT_BATCH: usize = 500;
const MAX_NAME: usize = 255;

/// Yang terakhir dipakai ada di belakang.
type Cache = Vec<(u64, Arc<Dataset>)>;

#[derive(Clone)]
pub struct Database {
    pool: MySqlPool,
    cache: Arc<Mutex<Cache>>,
}

impl Database {
    pub fn new(pool: MySqlPool) -> Self {
        Database { pool, cache: Arc::default() }
    }

    pub fn for_user(&self, user: u64) -> Store {
        Store { pool: self.pool.clone(), cache: self.cache.clone(), user }
    }
}

/// Data milik satu akun. Semua akses ke data lewat sini, jadi data akun lain tidak bisa terambil.
pub struct Store {
    pool: MySqlPool,
    cache: Arc<Mutex<Cache>>,
    user: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetInfo {
    pub id: u64,
    pub name: String,
    pub row_count: u32,
    pub columns: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Upload {
    pub id: u64,
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub sheets: Vec<SheetInfo>,
}

#[derive(Serialize)]
pub struct Segment {
    pub id: u64,
    pub name: String,
    pub filters: Filters,
}

/// Kolom asal file diabaikan supaya segmen dari file bulanan tetap berlaku di gabungannya.
fn signature(headers: &[String]) -> String {
    let mut sorted: Vec<&String> = headers.iter().filter(|name| !is_source(name)).collect();
    sorted.sort();
    let mut hasher = Sha256::new();
    for name in sorted {
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name);
    }
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn clip(name: &str) -> String {
    name.trim().chars().take(MAX_NAME).collect()
}

impl Store {
    async fn check(&self, dataset_id: u64) -> Result<()> {
        let found: Option<(u64,)> = sqlx::query_as(
            "SELECT d.id FROM datasets d JOIN uploads u ON u.id = d.upload_id WHERE d.id = ? AND u.user_id = ?",
        )
        .bind(dataset_id)
        .bind(self.user)
        .fetch_optional(&self.pool)
        .await?;
        found.map(|_| ()).ok_or(AppError::NotFound)
    }

    pub async fn add_upload(&self, file_name: &str, sheets: &[Sheet]) -> Result<Upload> {
        let mut tx = self.pool.begin().await?;
        let upload_id = sqlx::query("INSERT INTO uploads (file_name, user_id) VALUES (?, ?)")
            .bind(clip(file_name))
            .bind(self.user)
            .execute(&mut *tx)
            .await?
            .last_insert_id();
        for Sheet { name, table, overrides } in sheets {
            let dataset_id =
                sqlx::query("INSERT INTO datasets (upload_id, sheet_name, row_count, signature) VALUES (?, ?, ?, ?)")
                    .bind(upload_id)
                    .bind(clip(name))
                    .bind(table.rows.len() as u32)
                    .bind(signature(&table.headers))
                    .execute(&mut *tx)
                    .await?
                    .last_insert_id();
            for (batch, headers) in table.headers.chunks(INSERT_BATCH).enumerate() {
                QueryBuilder::new("INSERT INTO dataset_columns (dataset_id, position, name, type_override) ")
                    .push_values(headers.iter().enumerate(), |mut row, (i, header)| {
                        let position = batch * INSERT_BATCH + i;
                        let kind = overrides.get(position).copied().flatten().map(ColumnType::as_str);
                        row.push_bind(dataset_id).push_bind(position as u32).push_bind(header).push_bind(kind);
                    })
                    .build()
                    .execute(&mut *tx)
                    .await?;
            }
            for (batch, rows) in table.rows.chunks(INSERT_BATCH).enumerate() {
                QueryBuilder::new("INSERT INTO dataset_rows (dataset_id, position, cells) ")
                    .push_values(rows.iter().enumerate(), |mut row, (i, cells)| {
                        row.push_bind(dataset_id).push_bind((batch * INSERT_BATCH + i) as u32).push_bind(Json(cells));
                    })
                    .build()
                    .execute(&mut *tx)
                    .await?;
            }
        }
        tx.commit().await?;
        self.uploads().await?.into_iter().find(|u| u.id == upload_id).ok_or(AppError::NotFound)
    }

    /// Dari yang terbaru.
    pub async fn uploads(&self) -> Result<Vec<Upload>> {
        let rows: Vec<(u64, String, DateTime<Utc>, u64, String, u32)> = sqlx::query_as(
            "SELECT u.id, u.file_name, u.created_at, d.id, d.sheet_name, d.row_count
             FROM uploads u JOIN datasets d ON d.upload_id = u.id
             WHERE u.user_id = ? ORDER BY u.id DESC, d.id",
        )
        .bind(self.user)
        .fetch_all(&self.pool)
        .await?;
        let names: Vec<(u64, String)> = sqlx::query_as(
            "SELECT c.dataset_id, c.name FROM dataset_columns c
                 JOIN datasets d ON d.id = c.dataset_id JOIN uploads u ON u.id = d.upload_id
                 WHERE u.user_id = ? ORDER BY c.dataset_id, c.position",
        )
        .bind(self.user)
        .fetch_all(&self.pool)
        .await?;
        let mut columns: HashMap<u64, Vec<String>> = HashMap::new();
        for (dataset_id, name) in names {
            columns.entry(dataset_id).or_default().push(name);
        }
        let mut uploads: Vec<Upload> = Vec::new();
        for (id, file_name, created_at, dataset_id, name, row_count) in rows {
            if uploads.last().is_none_or(|u| u.id != id) {
                uploads.push(Upload { id, file_name, created_at, sheets: Vec::new() });
            }
            if let Some(upload) = uploads.last_mut() {
                let columns = columns.remove(&dataset_id).unwrap_or_default();
                upload.sheets.push(SheetInfo { id: dataset_id, name, row_count, columns });
            }
        }
        Ok(uploads)
    }

    pub async fn remove_upload(&self, id: u64) -> Result<()> {
        let mut cache = self.cache.lock().await;
        let removed = sqlx::query("DELETE FROM uploads WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(self.user)
            .execute(&self.pool)
            .await?;
        cache.clear();
        if removed.rows_affected() == 0 { Err(AppError::NotFound) } else { Ok(()) }
    }

    /// Isi asli sebuah sheet beserta tipe kolom pilihan pengguna.
    pub async fn table(&self, id: u64) -> Result<(RawTable, Vec<Option<ColumnType>>)> {
        self.check(id).await?;
        let columns: Vec<(String, Option<String>)> =
            sqlx::query_as("SELECT name, type_override FROM dataset_columns WHERE dataset_id = ? ORDER BY position")
                .bind(id)
                .fetch_all(&self.pool)
                .await?;
        if columns.is_empty() {
            return Err(AppError::NotFound);
        }
        let rows: Vec<(Json<Vec<Cell>>,)> =
            sqlx::query_as("SELECT cells FROM dataset_rows WHERE dataset_id = ? ORDER BY position")
                .bind(id)
                .fetch_all(&self.pool)
                .await?;
        let (headers, overrides) =
            columns.into_iter().map(|(name, kind)| (name, kind.as_deref().and_then(ColumnType::parse))).unzip();
        Ok((RawTable { headers, rows: rows.into_iter().map(|(Json(cells),)| cells).collect() }, overrides))
    }

    /// Cache dikunci selama memuat, jadi permintaan bersamaan tidak memuat data yang sama dua kali.
    pub async fn dataset(&self, id: u64) -> Result<Arc<Dataset>> {
        self.check(id).await?;
        let mut cache = self.cache.lock().await;
        if let Some(at) = cache.iter().position(|(key, _)| *key == id) {
            let hit = cache.remove(at);
            let data = hit.1.clone();
            cache.push(hit);
            return Ok(data);
        }
        let (raw, overrides) = self.table(id).await?;
        let data = tokio::task::spawn_blocking(move || Arc::new(Dataset::build(&raw, &overrides)))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        if cache.len() >= CACHED {
            cache.remove(0);
        }
        cache.push((id, data.clone()));
        Ok(data)
    }

    pub async fn set_column_type(&self, id: u64, position: u32, kind: ColumnType) -> Result<()> {
        self.check(id).await?;
        let mut cache = self.cache.lock().await;
        sqlx::query("UPDATE dataset_columns SET type_override = ? WHERE dataset_id = ? AND position = ?")
            .bind(kind.as_str())
            .bind(id)
            .bind(position)
            .execute(&self.pool)
            .await?;
        cache.retain(|(key, _)| *key != id);
        Ok(())
    }

    /// Segmen berlaku untuk semua file dengan nama kolom yang sama.
    pub async fn segments(&self, dataset_id: u64) -> Result<Vec<Segment>> {
        let rows: Vec<(u64, String, Json<Filters>)> = sqlx::query_as(
            "SELECT s.id, s.name, s.filters FROM segments s
             JOIN datasets d ON d.signature = s.signature JOIN uploads u ON u.id = d.upload_id
             WHERE d.id = ? AND u.user_id = ? AND s.user_id = u.user_id ORDER BY s.id",
        )
        .bind(dataset_id)
        .bind(self.user)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(id, name, Json(filters))| Segment { id, name, filters }).collect())
    }

    pub async fn add_segments(&self, dataset_id: u64, segments: &[(String, Filters)]) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        for (name, filters) in segments {
            let added = sqlx::query(
                "INSERT INTO segments (signature, name, filters, user_id)
                 SELECT d.signature, ?, ?, u.user_id FROM datasets d JOIN uploads u ON u.id = d.upload_id
                 WHERE d.id = ? AND u.user_id = ?",
            )
            .bind(clip(name))
            .bind(Json(filters))
            .bind(dataset_id)
            .bind(self.user)
            .execute(&mut *tx)
            .await?;
            if added.rows_affected() == 0 {
                return Err(AppError::NotFound);
            }
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn rename_segment(&self, id: u64, name: &str) -> Result<()> {
        let renamed = sqlx::query("UPDATE segments SET name = ? WHERE id = ? AND user_id = ?")
            .bind(clip(name))
            .bind(id)
            .bind(self.user)
            .execute(&self.pool)
            .await?;
        if renamed.rows_affected() == 0 { Err(AppError::NotFound) } else { Ok(()) }
    }

    pub async fn remove_segment(&self, id: u64) -> Result<()> {
        sqlx::query("DELETE FROM segments WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(self.user)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn clear_segments(&self, dataset_id: u64) -> Result<()> {
        sqlx::query(
            "DELETE s FROM segments s JOIN datasets d ON d.signature = s.signature JOIN uploads u ON u.id = d.upload_id
             WHERE d.id = ? AND u.user_id = ? AND s.user_id = u.user_id",
        )
        .bind(dataset_id)
        .bind(self.user)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_tidak_tergantung_urutan_kolom() {
        let sign = |names: &[&str]| signature(&names.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(sign(&["Kota", "Qty"]), sign(&["Qty", "Kota"]));
        assert_ne!(sign(&["Kota", "Qty"]), sign(&["KotaQty"]));
        assert_eq!(sign(&["Kota"]).len(), 64);
        assert_eq!(sign(&["Kota", "Asal file"]), sign(&["Kota"]));
    }
}
