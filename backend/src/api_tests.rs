//! Tes API dari ujung ke ujung dengan MySQL sungguhan. Setiap tes mendapat database sendiri.
//!
//! `DATABASE_URL` harus memakai akun yang boleh membuat database:
//! `cargo test -- --include-ignored`

use crate::cell::Cell;
use crate::parse::parse_file;
use crate::server::{Server, router};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tower::ServiceExt;

const PASSWORD: &str = "rahasia-tes";
const CSV: &str = "Laporan\n\nTanggal;Produk;Kota;Omzet\n\
    01/01/2025;Kopi;Medan;90.000\n01/01/2025;Kopi;Solo;10.000\n\
    02/01/2025;Teh;Medan;80.000\n02/01/2025;Teh;Solo;20.000\n\
    13/02/2025;Sabun;Medan;10.000\n13/02/2025;Sabun;Solo;90.000\n\
    14/02/2025;Sampo;Medan;5.000\n14/02/2025;Sampo;Solo;95.000\n";

struct App {
    router: Router,
    cookie: String,
}

struct Reply {
    status: StatusCode,
    cookie: String,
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
    /// Belum masuk.
    fn guest(pool: MySqlPool) -> Self {
        App { router: router(Server::new(pool, false), None), cookie: String::new() }
    }

    /// Masuk sebagai admin. Akunnya dibuat kalau belum ada.
    async fn new(pool: MySqlPool) -> Self {
        let mut app = App::guest(pool);
        let mut entered = app.post("/api/setup", json!({ "name": "admin", "password": PASSWORD })).await;
        if !entered.status.is_success() {
            entered = app.post("/api/session", json!({ "name": "admin", "password": PASSWORD })).await;
        }
        assert!(entered.status.is_success());
        app.cookie = entered.cookie;
        app
    }

    /// Aplikasi yang sama, dengan akun lain yang baru dibuat.
    async fn other(&self, name: &str) -> Self {
        let made = self.post("/api/users", json!({ "name": name })).await.ok();
        let entered = self.post("/api/session", json!({ "name": name, "password": made["password"] })).await;
        assert!(entered.status.is_success());
        App { router: self.router.clone(), cookie: entered.cookie }
    }

    async fn send(&self, mut request: Request<Body>) -> Reply {
        request.headers_mut().insert(header::COOKIE, self.cookie.parse().unwrap());
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let cookie = response.headers().get(header::SET_COOKIE).map(|value| value.to_str().unwrap());
        let cookie = cookie.and_then(|value| value.split(';').next()).unwrap_or_default().to_owned();
        Reply { status, cookie, bytes: to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec() }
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool).await;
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
    let app = App::new(pool.clone()).await;
    let id = app.dataset().await;
    app.call("PUT", &format!("/api/datasets/{id}/columns/1"), json!({ "type": "text" })).await.ok();
    // Aplikasi baru berarti cache kosong, seperti setelah server dinyalakan ulang.
    let info = App::new(pool).await.get(&format!("/api/datasets/{id}")).await.ok();
    assert_eq!(info["columns"][1]["type"], "text");
    assert_eq!(info["dimensions"], json!(["Kota"]));
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn hapus_file_dan_pesan_kesalahan(pool: MySqlPool) {
    let app = App::new(pool).await;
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

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn semua_data_butuh_login(pool: MySqlPool) {
    let id = App::new(pool.clone()).await.dataset().await;
    let guest = App::guest(pool);
    assert_eq!(guest.get("/api/session").await.ok(), json!({ "user": null, "setup": false }));
    for (method, path) in [
        ("GET", "uploads".to_owned()),
        ("POST", "uploads/sample".to_owned()),
        ("POST", "uploads/merge".to_owned()),
        ("DELETE", "uploads/1".to_owned()),
        ("GET", format!("datasets/{id}")),
        ("PUT", format!("datasets/{id}/columns/1")),
        ("POST", format!("datasets/{id}/values")),
        ("POST", format!("datasets/{id}/graph")),
        ("POST", format!("datasets/{id}/summary")),
        ("POST", format!("datasets/{id}/compare")),
        ("POST", format!("datasets/{id}/periods")),
        ("POST", format!("datasets/{id}/places")),
        ("POST", format!("datasets/{id}/rows")),
        ("POST", format!("datasets/{id}/csv")),
        ("POST", format!("datasets/{id}/xlsx")),
        ("GET", format!("datasets/{id}/segments")),
        ("POST", format!("datasets/{id}/segments")),
        ("DELETE", format!("datasets/{id}/segments")),
        ("POST", format!("datasets/{id}/segments/split")),
        ("PUT", "segments/1".to_owned()),
        ("DELETE", "segments/1".to_owned()),
        ("PUT", "password".to_owned()),
        ("GET", "users".to_owned()),
        ("POST", "users".to_owned()),
        ("DELETE", "users/1".to_owned()),
        ("POST", "users/1/password".to_owned()),
    ] {
        let reply = guest.call(method, &format!("/api/{path}"), json!({})).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
    assert_eq!(guest.upload("laporan.csv", CSV).await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn data_akun_lain_tidak_bisa_dibuka(pool: MySqlPool) {
    let owner = App::new(pool).await;
    let upload = owner.upload("rahasia.csv", CSV).await.ok();
    let id = upload["sheets"][0]["id"].as_u64().unwrap();
    let filters = json!({ "Kota": { "kind": "in", "values": ["Medan"] } });
    let segment = json!({ "name": "Medan", "filters": filters });
    let segments = format!("/api/datasets/{id}/segments");
    let made = owner.post(&segments, segment.clone()).await.ok();

    let other = owner.other("budi").await;
    assert_eq!(other.get("/api/uploads").await.ok(), json!([]));
    let rows = json!({ "filters": {} });
    for reply in [
        other.get(&format!("/api/datasets/{id}")).await,
        other.post(&format!("/api/datasets/{id}/rows"), rows.clone()).await,
        other.post(&format!("/api/datasets/{id}/csv"), rows).await,
        other.call("PUT", &format!("/api/datasets/{id}/columns/1"), json!({ "type": "text" })).await,
        other.post("/api/uploads/merge", json!({ "name": "X", "datasets": [id, id] })).await,
        other.post(&segments, segment).await,
        other.call("DELETE", &format!("/api/uploads/{}", upload["id"]), Value::Null).await,
        other.call("PUT", &format!("/api/segments/{}", made[0]["id"]), json!({ "name": "Curian" })).await,
    ] {
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
    }
    other.call("DELETE", &format!("/api/segments/{}", made[0]["id"]), Value::Null).await;
    other.call("DELETE", &segments, Value::Null).await;
    assert_eq!(owner.get(&segments).await.ok(), made);
    assert_eq!(owner.get("/api/uploads").await.ok()[0]["fileName"], "rahasia.csv");

    // Kolomnya sama, tapi segmen tetap milik masing-masing akun.
    let own = other.dataset().await;
    assert_eq!(other.get(&format!("/api/datasets/{own}/segments")).await.ok(), json!([]));
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn akun_pertama_hanya_sekali_dan_mewarisi_data_lama(pool: MySqlPool) {
    sqlx::query("INSERT INTO uploads (id, file_name) VALUES (7, 'lama.csv')").execute(&pool).await.unwrap();
    let old =
        "INSERT INTO datasets (upload_id, sheet_name, row_count, signature) VALUES (7, 'Data', 0, REPEAT('a', 64))";
    sqlx::query(old).execute(&pool).await.unwrap();
    let guest = App::guest(pool.clone());
    assert_eq!(guest.get("/api/session").await.ok(), json!({ "user": null, "setup": true }));
    let weak = guest.post("/api/setup", json!({ "name": "admin", "password": "pendek" })).await;
    assert_eq!(weak.status, StatusCode::BAD_REQUEST);

    let admin = App::new(pool).await;
    assert_eq!(admin.get("/api/uploads").await.ok()[0]["fileName"], "lama.csv");
    let again = guest.post("/api/setup", json!({ "name": "penyusup", "password": PASSWORD })).await;
    assert_eq!((again.status, again.cookie.as_str()), (StatusCode::BAD_REQUEST, ""));
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn password_diganti_dan_sesi_lama_berakhir(pool: MySqlPool) {
    let admin = App::new(pool).await;
    let user = admin.other("budi").await;
    let wrong = user.call("PUT", "/api/password", json!({ "current": "salah", "next": "password-baru" })).await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);

    let id = admin.get("/api/users").await.ok()[1]["id"].clone();
    let fresh = admin.post(&format!("/api/users/{id}/password"), json!({})).await.ok()["password"].clone();
    assert_eq!(user.get("/api/uploads").await.status, StatusCode::UNAUTHORIZED);
    let mut user = App { cookie: String::new(), ..user };
    user.cookie = user.post("/api/session", json!({ "name": "BUDI", "password": fresh })).await.cookie;
    let changed = user.call("PUT", "/api/password", json!({ "current": fresh, "next": "password-baru" })).await;
    assert_eq!(user.get("/api/uploads").await.status, StatusCode::UNAUTHORIZED);
    user.cookie = changed.cookie;
    user.get("/api/uploads").await.ok();

    user.call("DELETE", "/api/session", Value::Null).await.ok();
    assert_eq!(user.get("/api/uploads").await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn hanya_admin_yang_mengatur_akun(pool: MySqlPool) {
    let admin = App::new(pool).await;
    let user = admin.other("budi").await;
    user.dataset().await;
    assert_eq!(user.get("/api/users").await.status, StatusCode::FORBIDDEN);
    assert_eq!(user.post("/api/users", json!({ "name": "teman" })).await.status, StatusCode::FORBIDDEN);
    assert_eq!(user.post("/api/users/1/password", json!({})).await.status, StatusCode::FORBIDDEN);
    assert_eq!(admin.post("/api/users", json!({ "name": "Budi" })).await.status, StatusCode::BAD_REQUEST);

    let id = admin.get("/api/users").await.ok()[1]["id"].clone();
    admin.call("DELETE", &format!("/api/users/{id}"), Value::Null).await.ok();
    assert_eq!(user.get("/api/uploads").await.status, StatusCode::UNAUTHORIZED);
    // Admin tidak bisa menghapus akunnya sendiri, jadi selalu ada yang bisa mengatur.
    assert_eq!(admin.call("DELETE", "/api/users/1", Value::Null).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn tebakan_password_dibatasi(pool: MySqlPool) {
    let app = App::new(pool).await;
    let attempt = |password: &'static str| app.post("/api/session", json!({ "name": "admin", "password": password }));
    for _ in 0..5 {
        assert_eq!(attempt("tebakan").await.status, StatusCode::BAD_REQUEST);
    }
    assert_eq!(attempt("tebakan").await.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(attempt(PASSWORD).await.status, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
#[ignore = "butuh MySQL"]
async fn permintaan_dari_situs_lain_ditolak(pool: MySqlPool) {
    let app = App::new(pool).await;
    let send = |origin: &'static str| {
        let request = Request::post("/api/uploads/sample").header(header::HOST, "komputerku:8080");
        app.send(request.header(header::ORIGIN, origin).body(Body::empty()).unwrap())
    };
    assert_eq!(send("http://jahat.example").await.status, StatusCode::FORBIDDEN);
    assert_eq!(send("null").await.status, StatusCode::FORBIDDEN);
    assert_eq!(send("http://komputerku:8080").await.status, StatusCode::OK);
}
