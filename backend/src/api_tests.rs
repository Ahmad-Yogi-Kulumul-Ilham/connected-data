//! Tes API dari ujung ke ujung dengan MySQL sungguhan. Setiap tes mendapat database sendiri.
//!
//! `DATABASE_URL` harus memakai akun yang boleh membuat database:
//! `cargo test -- --include-ignored`

use crate::api::router;
use crate::cell::Cell;
use crate::parse::parse_file;
use crate::store::Store;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tower::ServiceExt;

const CSV: &str = "Laporan\n\nTanggal;Produk;Kota;Omzet\n\
    01/01/2025;Kopi;Medan;90.000\n01/01/2025;Kopi;Solo;10.000\n\
    02/01/2025;Teh;Medan;80.000\n02/01/2025;Teh;Solo;20.000\n\
    13/02/2025;Sabun;Medan;10.000\n13/02/2025;Sabun;Solo;90.000\n\
    14/02/2025;Sampo;Medan;5.000\n14/02/2025;Sampo;Solo;95.000\n";

struct App {
    router: Router,
}

struct Reply {
    status: StatusCode,
    bytes: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }

    /// Isi jawaban, setelah memastikan permintaannya berhasil.
    fn ok(self) -> Value {
        assert!(self.status.is_success(), "{} {}", self.status, String::from_utf8_lossy(&self.bytes));
        self.json()
    }
}

impl App {
    fn new(pool: MySqlPool) -> Self {
        App { router: router(Store::new(pool)) }
    }

    async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        Reply { status, bytes: to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec() }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> Reply {
        let request = Request::builder().method(method).uri(path).header(header::CONTENT_TYPE, "application/json");
        self.send(request.body(Body::from(body.to_string())).unwrap()).await
    }

    async fn get(&self, path: &str) -> Reply {
        self.call("GET", path, Value::Null).await
    }

    async fn post(&self, path: &str, body: Value) -> Reply {
        self.call("POST", path, body).await
    }

    async fn upload(&self, name: &str, content: &str) -> Reply {
        let body = format!(
            "--batas\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\r\n{content}\r\n--batas--\r\n"
        );
        let request = Request::post("/api/uploads").header(header::CONTENT_TYPE, "multipart/form-data; boundary=batas");
        self.send(request.body(Body::from(body)).unwrap()).await
    }

    /// Upload CSV contoh dan kembalikan id dataset-nya.
    async fn dataset(&self) -> u64 {
        self.upload("laporan.csv", CSV).await.ok()["sheets"][0]["id"].as_u64().unwrap()
    }
}

fn omzet() -> Value {
    json!({ "column": "Omzet", "agg": "sum" })
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn upload_sampai_graf(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let info = app.get(&format!("/api/datasets/{id}")).await.ok();
    assert_eq!(info["fileName"], "laporan.csv");
    assert_eq!(info["dimensions"], json!(["Produk", "Kota"]));
    assert_eq!(info["date"], "Tanggal");

    let query = json!({
        "mode": "similar", "dimension": "Produk", "basis": ["Kota"], "filters": {}, "measure": omzet(), "limit": 40
    });
    let graph = app.post(&format!("/api/datasets/{id}/graph"), query).await.ok();
    assert_eq!(graph["nodes"].as_array().unwrap().len(), 4);
    assert_eq!(graph["edges"].as_array().unwrap().len(), 2);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn filter_ringkasan_dan_tabel_selalu_sama(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let filters = json!({ "Kota": { "kind": "in", "values": ["Medan"] } });
    let summary = json!({ "filters": filters, "measure": omzet(), "item": null });
    let summary = app.post(&format!("/api/datasets/{id}/summary"), summary).await.ok();
    let rows = app.post(&format!("/api/datasets/{id}/rows"), json!({ "filters": filters })).await.ok();
    assert_eq!((summary["amount"].as_f64(), summary["rows"].as_u64()), (Some(185_000.0), Some(4)));
    assert_eq!(rows["total"], 4);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn unduhan_mengikuti_filter_dan_urutan(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let query = json!({
        "filters": { "Kota": { "kind": "in", "values": ["Medan"] } },
        "sort": { "column": "Omzet", "down": false }
    });
    let csv = app.post(&format!("/api/datasets/{id}/csv"), query.clone()).await;
    let csv = String::from_utf8(csv.bytes).unwrap();
    assert_eq!(csv.lines().nth(1), Some("2025-02-14,Sampo,Medan,5000"));

    let xlsx = app.post(&format!("/api/datasets/{id}/xlsx"), query).await;
    let sheets = parse_file("unduhan.xlsx", xlsx.bytes).unwrap();
    assert_eq!(sheets[0].table.rows.len(), 4);
    assert_eq!(sheets[0].table.rows[0], ["2025-02-14".into(), "Sampo".into(), "Medan".into(), Cell::Number(5000.0)]);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn segmen_dipakai_bersama_file_berkolom_sama(pool: MySqlPool) {
    let app = App::new(pool);
    let (first, second) = (app.dataset().await, app.dataset().await);
    let split = json!({ "column": "Kota", "filters": {}, "measure": omzet() });
    let made = app.post(&format!("/api/datasets/{first}/segments/split"), split).await.ok();
    assert_eq!(made.as_array().unwrap().len(), 2);
    assert_eq!(app.get(&format!("/api/datasets/{second}/segments")).await.ok(), made);

    let compare = json!({ "measure": omzet(), "top": "Produk" });
    let compared = app.post(&format!("/api/datasets/{second}/compare"), compare).await.ok();
    assert_eq!(compared.as_array().unwrap().len(), 2);

    app.call("DELETE", &format!("/api/segments/{}", made[0]["id"]), Value::Null).await.ok();
    assert_eq!(app.get(&format!("/api/datasets/{first}/segments")).await.ok().as_array().unwrap().len(), 1);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn letak_kota_di_peta(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let query = json!({ "filters": {}, "measure": omzet(), "column": null });
    let found = app.post(&format!("/api/datasets/{id}/places"), query).await.ok();
    assert_eq!((&found["column"], &found["total"]), (&json!("Kota"), &json!(2)));
    assert_eq!(found["places"][0]["name"], "Solo");
    assert!(found["places"].as_array().unwrap().iter().all(|p| p["at"][0].is_f64()));
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn bandingkan_dua_bulan(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let query = json!({
        "filters": {}, "measure": omzet(), "dimension": "Kota",
        "current": { "from": "2025-02-01", "to": "2025-02-14" },
        "previous": { "from": "2025-01-01", "to": "2025-01-14" }
    });
    let report = app.post(&format!("/api/datasets/{id}/periods"), query).await.ok();
    assert_eq!((&report["current"]["amount"], &report["previous"]["amount"]), (&json!(200_000.0), &json!(200_000.0)));
    assert_eq!(report["changes"][0], json!({ "name": "Medan", "current": 15_000.0, "previous": 170_000.0 }));
    assert_eq!(report["totalChanges"], 2);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn gabung_dua_file(pool: MySqlPool) {
    let app = App::new(pool);
    let first = app.dataset().await;
    let march = "Tanggal;Produk;Kota;Omzet\n01/03/2025;Kopi;Medan;70.000\n";
    let second = app.upload("maret.csv", march).await.ok()["sheets"][0]["id"].as_u64().unwrap();
    app.call("PUT", &format!("/api/datasets/{first}/columns/1"), json!({ "type": "text" })).await.ok();
    let filters = json!({ "Kota": { "kind": "in", "values": ["Medan"] } });
    app.post(&format!("/api/datasets/{first}/segments"), json!({ "name": "Medan", "filters": filters })).await.ok();

    let merged = app.post("/api/uploads/merge", json!({ "name": "Q1", "datasets": [first, second] })).await.ok();
    assert_eq!((&merged["fileName"], &merged["sheets"][0]["rowCount"]), (&json!("Q1"), &json!(9)));
    assert_eq!(merged["sheets"][0]["columns"], json!(["Tanggal", "Produk", "Kota", "Omzet", "Asal file"]));

    let id = &merged["sheets"][0]["id"];
    let info = app.get(&format!("/api/datasets/{id}")).await.ok();
    assert_eq!(info["columns"][1]["type"], "text");
    assert_eq!(info["columns"][0]["bounds"], json!(["2025-01-01", "2025-03-01"]));
    let compare = json!({ "measure": omzet(), "top": "Asal file" });
    let compared = app.post(&format!("/api/datasets/{id}/compare"), compare).await.ok();
    assert_eq!(compared[0]["amount"], 255_000.0);
    assert_eq!(compared[0]["top"][1], json!({ "name": "maret", "amount": 70_000.0 }));

    let other = app.upload("lain.csv", "Nama;Umur\nBudi;30\n").await.ok()["sheets"][0]["id"].clone();
    let wrong = app.post("/api/uploads/merge", json!({ "name": "X", "datasets": [first, other] })).await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn ganti_nama_segmen(pool: MySqlPool) {
    let app = App::new(pool);
    let id = app.dataset().await;
    let filters = json!({ "Kota": { "kind": "in", "values": ["Medan"] } });
    let segments = format!("/api/datasets/{id}/segments");
    let made = app.post(&segments, json!({ "name": "Lama", "filters": filters })).await.ok();
    let path = format!("/api/segments/{}", made[0]["id"]);

    // Nama yang sama tetap dianggap berhasil.
    for name in ["  Sumatra Utara ", "Sumatra Utara"] {
        app.call("PUT", &path, json!({ "name": name })).await.ok();
    }
    let renamed = app.get(&segments).await.ok();
    assert_eq!((&renamed[0]["name"], &renamed[0]["filters"]), (&json!("Sumatra Utara"), &filters));

    assert_eq!(app.call("PUT", &path, json!({ "name": " " })).await.status, StatusCode::BAD_REQUEST);
    let missing = app.call("PUT", "/api/segments/999999", json!({ "name": "X" })).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn tipe_kolom_tersimpan(pool: MySqlPool) {
    let app = App::new(pool.clone());
    let id = app.dataset().await;
    app.call("PUT", &format!("/api/datasets/{id}/columns/1"), json!({ "type": "text" })).await.ok();
    // Aplikasi baru berarti cache kosong, seperti setelah server dinyalakan ulang.
    let info = App::new(pool).get(&format!("/api/datasets/{id}")).await.ok();
    assert_eq!(info["columns"][1]["type"], "text");
    assert_eq!(info["dimensions"], json!(["Kota"]));
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn hapus_file_dan_pesan_kesalahan(pool: MySqlPool) {
    let app = App::new(pool);
    let upload = app.upload("laporan.csv", CSV).await.ok();
    app.call("DELETE", &format!("/api/uploads/{}", upload["id"]), Value::Null).await.ok();
    let gone = app.get(&format!("/api/datasets/{}", upload["sheets"][0]["id"])).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);

    let wrong = app.upload("foto.pdf", "x").await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    assert!(wrong.json()["error"].as_str().unwrap().contains("belum didukung"));

    let id = app.dataset().await;
    let unknown = json!({ "filters": { "Entah": { "kind": "in", "values": ["x"] } } });
    assert_eq!(app.post(&format!("/api/datasets/{id}/rows"), unknown).await.status, StatusCode::BAD_REQUEST);
}
