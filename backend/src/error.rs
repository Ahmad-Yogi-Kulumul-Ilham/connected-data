use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    /// Kesalahan yang bisa diperbaiki pengguna; pesannya ditampilkan apa adanya.
    Invalid(String),
    /// Belum masuk atau sesinya berakhir.
    SignedOut,
    Forbidden,
    TooMany,
    NotFound,
    TooLarge,
    /// Detailnya hanya dicatat di log server.
    Internal(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Invalid(message) => (StatusCode::BAD_REQUEST, message),
            AppError::SignedOut => (StatusCode::UNAUTHORIZED, "Sesi berakhir. Silakan masuk lagi.".into()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Akun ini tidak boleh melakukan itu.".into()),
            AppError::TooMany => (
                StatusCode::TOO_MANY_REQUESTS,
                "Terlalu banyak percobaan. Tunggu setengah menit, lalu coba lagi.".into(),
            ),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Data ini tidak ada atau sudah dihapus.".into()),
            AppError::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "File terlalu besar. Maksimal 50 MB.".into()),
            AppError::Internal(detail) => {
                eprintln!("kesalahan server: {detail}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Server sedang bermasalah. Coba lagi sebentar.".into())
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
