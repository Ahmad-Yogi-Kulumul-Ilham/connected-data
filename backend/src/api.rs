//! Alamat API dan penghubungnya ke penyimpanan dan analisis.

use crate::analysis::{CompareQuery, GraphQuery, RowsQuery, SplitQuery, SummaryQuery, ValuesQuery};
use crate::dataset::{Column, ColumnType, Dataset};
use crate::error::{AppError, Result};
use crate::export;
use crate::filter::{Filters, filters_fit};
use crate::graph::basis_candidates;
use crate::merge::{Part, merge};
use crate::parse::{Sheet, parse_file};
use crate::period::PeriodQuery;
use crate::places::PlacesQuery;
use crate::sample::sample_table;
use crate::store::{Segment, SheetInfo, Store, Upload};
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const MAX_UPLOAD: usize = 50 * 1024 * 1024;

pub fn router(store: Store) -> Router {
    Router::new()
        .route("/api/uploads", get(list_uploads).post(upload))
        .route("/api/uploads/sample", post(upload_sample))
        .route("/api/uploads/merge", post(merge_uploads))
        .route("/api/uploads/{id}", delete(remove_upload))
        .route("/api/datasets/{id}", get(dataset))
        .route("/api/datasets/{id}/columns/{index}", put(set_column_type))
        .route("/api/datasets/{id}/values", post(values))
        .route("/api/datasets/{id}/graph", post(graph))
        .route("/api/datasets/{id}/summary", post(summary))
        .route("/api/datasets/{id}/compare", post(compare))
        .route("/api/datasets/{id}/periods", post(periods))
        .route("/api/datasets/{id}/places", post(places))
        .route("/api/datasets/{id}/rows", post(rows))
        .route("/api/datasets/{id}/csv", post(csv))
        .route("/api/datasets/{id}/xlsx", post(xlsx))
        .route("/api/datasets/{id}/segments", get(segments).post(add_segment).delete(clear_segments))
        .route("/api/datasets/{id}/segments/split", post(split))
        .route("/api/segments/{id}", put(rename_segment).delete(remove_segment))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD))
        .with_state(store)
}

/// Pekerjaan berat dijalankan di luar thread async supaya permintaan lain tidak ikut menunggu.
async fn heavy<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(work).await.map_err(|e| AppError::Internal(e.to_string()))?
}

async fn analyse<T: Serialize + Send + 'static>(
    store: &Store,
    id: u64,
    work: impl FnOnce(&Dataset) -> Result<T> + Send + 'static,
) -> Result<Json<T>> {
    let data: Arc<Dataset> = store.dataset(id).await?;
    heavy(move || work(&data)).await.map(Json)
}

async fn list_uploads(State(store): State<Store>) -> Result<Json<Vec<Upload>>> {
    store.uploads().await.map(Json)
}

async fn upload(State(store): State<Store>, mut form: Multipart) -> Result<Json<Upload>> {
    let failed = |e: axum::extract::multipart::MultipartError| match e.status() {
        StatusCode::PAYLOAD_TOO_LARGE => AppError::TooLarge,
        _ => AppError::Invalid("Upload terputus. Coba lagi.".into()),
    };
    while let Some(field) = form.next_field().await.map_err(failed)? {
        let Some(name) = field.file_name().map(str::to_owned) else { continue };
        let bytes = field.bytes().await.map_err(failed)?.to_vec();
        let for_parse = name.clone();
        let sheets = heavy(move || parse_file(&for_parse, bytes).map_err(AppError::Invalid)).await?;
        return store.add_upload(&name, &sheets).await.map(Json);
    }
    Err(AppError::Invalid("Tidak ada file yang dikirim.".into()))
}

async fn upload_sample(State(store): State<Store>) -> Result<Json<Upload>> {
    store.add_upload("Data contoh (karangan)", &[Sheet::new("Penjualan", sample_table())]).await.map(Json)
}

#[derive(Deserialize)]
struct MergeInput {
    name: String,
    datasets: Vec<u64>,
}

const MAX_MERGED: usize = 60;

async fn merge_uploads(State(store): State<Store>, Json(input): Json<MergeInput>) -> Result<Json<Upload>> {
    if input.name.trim().is_empty() {
        return Err(AppError::Invalid("Beri nama untuk hasil gabungannya.".into()));
    }
    if input.datasets.len() > MAX_MERGED {
        return Err(AppError::Invalid(format!("Maksimal {MAX_MERGED} file sekali gabung.")));
    }
    let uploads = store.uploads().await?;
    let mut parts = Vec::new();
    for id in input.datasets {
        let found = uploads.iter().find_map(|u| u.sheets.iter().find(|s| s.id == id).map(|s| (u, s)));
        let (upload, sheet) = found.ok_or(AppError::NotFound)?;
        let file = upload.file_name.rsplit_once('.').map_or(upload.file_name.as_str(), |(name, _)| name);
        let label = if upload.sheets.len() > 1 { format!("{file} - {}", sheet.name) } else { file.to_owned() };
        let (table, overrides) = store.table(id).await?;
        parts.push(Part { label, table, overrides });
    }
    let sheet = heavy(move || merge(&parts).map_err(AppError::Invalid)).await?;
    store.add_upload(&input.name, &[sheet]).await.map(Json)
}

async fn remove_upload(State(store): State<Store>, Path(id): Path<u64>) -> Result<StatusCode> {
    store.remove_upload(id).await.map(|()| StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DatasetInfo {
    id: u64,
    file_name: String,
    sheets: Vec<SheetInfo>,
    row_count: usize,
    columns: Vec<Column>,
    /// Nama kolom kategori, dari yang paling mungkin dicari.
    dimensions: Vec<String>,
    /// Kolom yang bisa dipakai membandingkan kemiripan.
    basis: Vec<String>,
    date: Option<String>,
}

async fn info(store: &Store, id: u64) -> Result<Json<DatasetInfo>> {
    let uploads = store.uploads().await?;
    let upload = uploads.into_iter().find(|u| u.sheets.iter().any(|s| s.id == id)).ok_or(AppError::NotFound)?;
    let data = store.dataset(id).await?;
    let names = |columns: Vec<&Column>| columns.into_iter().map(|c| c.name.clone()).collect();
    Ok(Json(DatasetInfo {
        id,
        file_name: upload.file_name,
        sheets: upload.sheets,
        row_count: data.rows.len(),
        columns: data.columns.clone(),
        dimensions: names(data.dimensions()),
        basis: names(basis_candidates(&data)),
        date: data.date().map(|c| c.name.clone()),
    }))
}

async fn dataset(State(store): State<Store>, Path(id): Path<u64>) -> Result<Json<DatasetInfo>> {
    info(&store, id).await
}

#[derive(Deserialize)]
struct TypeInput {
    #[serde(rename = "type")]
    kind: ColumnType,
}

async fn set_column_type(
    State(store): State<Store>,
    Path((id, index)): Path<(u64, u32)>,
    Json(input): Json<TypeInput>,
) -> Result<Json<DatasetInfo>> {
    store.set_column_type(id, index, input.kind).await?;
    info(&store, id).await
}

async fn values(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<ValuesQuery>,
) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn graph(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<GraphQuery>,
) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn summary(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<SummaryQuery>,
) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn compare(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<CompareQuery>,
) -> Result<impl IntoResponse> {
    let segments = store.segments(id).await?;
    analyse(&store, id, move |data| q.run(data, &segments)).await
}

async fn periods(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<PeriodQuery>,
) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn places(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<PlacesQuery>,
) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn rows(State(store): State<Store>, Path(id): Path<u64>, Json(q): Json<RowsQuery>) -> Result<impl IntoResponse> {
    analyse(&store, id, move |data| q.run(data)).await
}

async fn csv(State(store): State<Store>, Path(id): Path<u64>, Json(q): Json<RowsQuery>) -> Result<impl IntoResponse> {
    let data = store.dataset(id).await?;
    let bytes = heavy(move || export::csv(&data, &q.find(&data)?)).await?;
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], bytes))
}

const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

async fn xlsx(State(store): State<Store>, Path(id): Path<u64>, Json(q): Json<RowsQuery>) -> Result<impl IntoResponse> {
    let data = store.dataset(id).await?;
    let bytes = heavy(move || export::xlsx(&data, &q.find(&data)?)).await?;
    Ok(([(header::CONTENT_TYPE, XLSX)], bytes))
}

async fn segments(State(store): State<Store>, Path(id): Path<u64>) -> Result<Json<Vec<Segment>>> {
    store.segments(id).await.map(Json)
}

#[derive(Deserialize)]
struct SegmentInput {
    name: String,
    filters: Filters,
}

async fn add_segment(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(input): Json<SegmentInput>,
) -> Result<Json<Vec<Segment>>> {
    if input.name.trim().is_empty() || input.filters.is_empty() {
        return Err(AppError::Invalid("Segmen butuh nama dan minimal satu filter.".into()));
    }
    if !filters_fit(&*store.dataset(id).await?, &input.filters) {
        return Err(AppError::Invalid("Filter ini tidak cocok dengan kolom di data.".into()));
    }
    store.add_segments(id, &[(input.name, input.filters)]).await?;
    store.segments(id).await.map(Json)
}

async fn split(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(q): Json<SplitQuery>,
) -> Result<Json<Vec<Segment>>> {
    let (data, existing) = (store.dataset(id).await?, store.segments(id).await?);
    let made = heavy(move || q.run(&data, &existing)).await?;
    store.add_segments(id, &made).await?;
    store.segments(id).await.map(Json)
}

async fn clear_segments(State(store): State<Store>, Path(id): Path<u64>) -> Result<StatusCode> {
    store.clear_segments(id).await.map(|()| StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct NameInput {
    name: String,
}

async fn rename_segment(
    State(store): State<Store>,
    Path(id): Path<u64>,
    Json(input): Json<NameInput>,
) -> Result<StatusCode> {
    if input.name.trim().is_empty() {
        return Err(AppError::Invalid("Nama segmen tidak boleh kosong.".into()));
    }
    store.rename_segment(id, &input.name).await.map(|()| StatusCode::NO_CONTENT)
}

async fn remove_segment(State(store): State<Store>, Path(id): Path<u64>) -> Result<StatusCode> {
    store.remove_segment(id).await.map(|()| StatusCode::NO_CONTENT)
}
