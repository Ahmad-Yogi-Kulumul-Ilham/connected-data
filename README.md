# Connected Data

[![Tes](https://github.com/Ahmad-Yogi-Kulumul-Ilham/connected-data/actions/workflows/tes.yml/badge.svg?branch=main)](https://github.com/Ahmad-Yogi-Kulumul-Ilham/connected-data/actions/workflows/tes.yml)

Seperti [Connected Papers](https://www.connectedpapers.com), tapi untuk data Excel / CSV. Upload file, lalu lihat
produk, lokasi, atau data lain yang polanya mirip dan saling terhubung.

| Folder      | Isi                                                      |
| ----------- | -------------------------------------------------------- |
| `frontend/` | Vue 3 + TypeScript (Vite). Tampilan dan gambar graf.     |
| `backend/`  | Rust (Axum + SQLx). Membaca file, menyaring, menghitung. |
| Database    | MySQL 8.4. Menyimpan akun, file, tipe kolom, dan segmen. |

## Menjalankan

Butuh [Rust](https://rustup.rs) 1.94+ dan [Node.js](https://nodejs.org) 22.12+. Di Windows, Rust juga butuh
Visual Studio Build Tools (C++).

**1. MySQL.** Di Windows, skrip ini mengunduh MySQL portabel, membuat database, dan mengisi `backend/.env`:

```bash
powershell -ExecutionPolicy Bypass -File backend/scripts/mysql.ps1
```

Jalankan lagi setiap laptop baru dinyalakan. Untuk mematikan, tambahkan `stop` di belakangnya.

Sudah punya MySQL 8 sendiri? Buat database kosong, salin `backend/.env.example` jadi `backend/.env`, lalu isi
`DATABASE_URL`. Tabel dibuat otomatis saat backend pertama kali jalan.

**2. Backend**, di terminal pertama. Kompilasi pertama butuh beberapa menit.

```bash
cd backend
cargo run --release
```

**3. Frontend**, di terminal kedua:

```bash
cd frontend
npm install
npm run dev
```

Buka alamat yang muncul di terminal, lalu buat akun pertama. Belum punya file? Klik **Coba data contoh**.

### Buka dari komputer lain

Buat akun pertama dulu dari komputer ini. Setelah itu:

1. Build tampilannya: `cd frontend && npm run build`
2. Isi `BIND_ADDRESS=0.0.0.0:8080` di `backend/.env`, lalu jalankan ulang backend. Izinkan kalau Windows Firewall
   bertanya, cukup untuk jaringan privat.
3. Dari komputer lain di jaringan yang sama, buka `http://ALAMAT-IP-KOMPUTER-INI:8080`. Alamat IP-nya bisa dilihat
   dengan `ipconfig`.

Akun untuk orang lain dibuat dari menu akun di kanan atas. Baca juga bagian [Keamanan](#keamanan).

## Fitur

### Akun

Admin membuat akun untuk orang lain dan memberikan password awalnya. File dan segmen tiap akun terpisah.

![Dialog akun dengan password awal untuk akun baru](docs/gambar/akun.png)

### Upload Excel dan CSV

Bisa `.xlsx`, `.xls`, dan `.csv` sampai 50 MB. Judul laporan di atas header dilewati, dan sheet bisa dipilih.
File tersimpan di MySQL, jadi bisa dibuka lagi kapan saja.

![Halaman awal dengan tombol pilih file dan daftar file tersimpan](docs/gambar/halaman-awal.png)

### Gabungkan beberapa file

Pilih beberapa laporan bulanan sekaligus, lalu satukan jadi satu data. Kolom dicocokkan dari namanya, dan kolom
“Asal file” ditambahkan supaya asal tiap baris tetap kelihatan. Sheet di file yang sama juga bisa digabungkan.

![Memilih tiga file bulanan untuk digabungkan](docs/gambar/gabung-file.png)

### Tipe kolom otomatis

Tanggal, angka, dan kategori ditebak dari isinya, termasuk `1.234.567,89` dan `31/12/2025`. Kalau keliru, bisa
diubah manual. Sel yang tidak terbaca dilaporkan jumlahnya.

![Dialog untuk mengubah tipe kolom](docs/gambar/tipe-kolom.png)

### Graf kemiripan

Titik terhubung kalau polanya mirip. Ukuran titik mengikuti nilai yang dipilih, dan warnanya mengikuti rata-rata
tanggal.

![Graf produk yang saling terhubung karena pola penjualannya mirip](docs/gambar/graf-kemiripan.png)

### Detail dan alasannya

Klik sebuah titik untuk melihat total, tren, dan yang paling mirip beserta alasannya. Kelompok yang mirip bisa langsung
dijadikan segmen.

![Panel detail Kopi Susu dengan daftar produk yang paling mirip](docs/gambar/detail-titik.png)

### Graf hubungan

Menghubungkan nilai dari kolom berbeda yang muncul di baris yang sama, misalnya produk dengan kota. Bisa sampai tiga
kolom sekaligus.

![Graf yang menghubungkan produk dengan kota](docs/gambar/graf-hubungan.png)

### Peta

Kota, kabupaten, provinsi, dan negara langsung dikenali dari namanya, termasuk `Kab. Malang`, `Jogja`, dan `Jabar`.
Untuk toko atau cabang, tambahkan kolom `Latitude` dan `Longitude`. Petanya ada di dalam aplikasi, jadi nama lokasi
tidak dikirim ke layanan lain.

![Peta penjualan per kota dengan Medan terpilih](docs/gambar/peta.png)

### Ekspor gambar

Unduh graf yang sedang terlihat sebagai PNG, lengkap dengan judul, filter yang aktif, dan keterangan warnanya.

![Hasil ekspor graf kemiripan produk](docs/gambar/ekspor-png.png)

### Filter

Saring per tanggal, produk, lokasi, angka, atau kolom lain. Graf, ringkasan, dan tabel ikut berubah.

![Filter kota dengan Jakarta dan Bandung terpilih](docs/gambar/filter.png)

### Segmen dan perbandingannya

Simpan kombinasi filter sebagai segmen, atau buat otomatis satu segmen untuk tiap nilai di sebuah kolom. Segmen
bisa diganti namanya, dan berlaku untuk semua file dengan nama kolom yang sama.

![Tabel perbandingan segmen per wilayah](docs/gambar/bandingkan-segmen.png)

### Bandingkan dua periode

Bulan terakhir dengan bulan sebelumnya, dengan tahun lalu, per triwulan, atau tanggal pilihan sendiri. Kelihatan apa
yang paling banyak naik dan turun. Bulan yang belum penuh dibandingkan sampai tanggal yang sama.

![Perubahan penjualan tiap produk dari November ke Desember](docs/gambar/bandingkan-periode.png)

### Tabel dan unduhan

Cari, urutkan, lalu unduh hasil filter sebagai Excel atau CSV. Di Excel, tanggal dan angka tetap bisa dihitung.

![Tabel data yang sudah difilter](docs/gambar/tabel.png)

### Mode gelap

Mengikuti pengaturan perangkat.

![Tampilan graf dalam mode gelap](docs/gambar/mode-gelap.png)

## Cara membaca graf kemiripan

Misalnya titiknya adalah produk. Untuk tiap produk, aplikasi menghitung sebaran penjualannya di kota, channel, bulan,
dan seterusnya, lalu membandingkannya dengan sebaran seluruh data. Dua produk terhubung kalau penyimpangannya searah,
misalnya sama-sama lebih laku di Medan dibanding rata-rata.

Tiap titik memilih maksimal 3 hubungan terkuatnya. Kemiripan menunjukkan pola yang sama, bukan sebab-akibat.

## Keamanan

- Semua data butuh login, dan tiap akun hanya melihat file dan segmennya sendiri. Admin juga begitu, tapi admin bisa
  membuatkan password baru atau menghapus akun lain.
- Password disimpan sebagai hash Argon2id. Setelah 5 kali salah, percobaan berikutnya harus menunggu 30 detik.
- Sesi berlaku 30 hari. Mengganti password mengeluarkan akun itu dari perangkat lain.
- Backend menolak dibuka ke jaringan selama belum ada akun. MySQL tetap hanya bisa dibuka dari komputer yang sama.
- File Excel/CSV dan `.env` tidak ikut ter-commit karena ada di `.gitignore`.

Lewat `http://`, password dan data **tidak dienkripsi** di jaringan. Pakai hanya di jaringan yang kamu percaya, seperti
WiFi rumah atau kantor. Kalau mau dibuka dari internet, pasang HTTPS di depannya (misalnya dengan Caddy) dan isi
`COOKIE_SECURE=1` di `backend/.env`.

Admin lupa password? Jalankan ini di komputer yang menjalankan backend:

```bash
cd backend
cargo run --release -- atur-ulang-password NAMA_AKUN
```

## Perintah lain

```bash
cd backend && cargo test && cargo clippy
cd frontend && npm test && npm run build
```

Tes API butuh akun MySQL yang boleh membuat database, dan membuat database terpisah untuk tiap tes:

```bash
cd backend
DATABASE_URL=mysql://root:PASSWORD@127.0.0.1:3306/tes cargo test -- --include-ignored
```

Semua tes juga jalan otomatis di GitHub untuk setiap pull request.

## Sumber data peta

Koordinat tempat dari [GeoNames](https://www.geonames.org) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)),
diringkas oleh `frontend/scripts/tempat.mjs`. Garis negara dari [Natural Earth](https://www.naturalearthdata.com) (domain
publik) lewat [world-atlas](https://github.com/topojson/world-atlas).
