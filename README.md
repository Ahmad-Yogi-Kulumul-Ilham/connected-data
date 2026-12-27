# Connected Data

Seperti [Connected Papers](https://www.connectedpapers.com), tapi untuk data Excel / CSV. Upload file, lalu lihat
produk, lokasi, atau data lain yang polanya mirip dan saling terhubung.

File diproses di browser dan tidak dikirim ke server.

## Menjalankan

Butuh Node.js 22.12 atau lebih baru.

```bash
npm install
npm run dev
```

Buka alamat yang muncul di terminal. Belum punya file? Klik **Coba data contoh**.

## Fitur

- **Upload** `.xlsx`, `.xls`, dan `.csv`. Judul laporan di atas header dilewati, dan sheet bisa dipilih.
- **Tipe kolom otomatis**, termasuk angka `1.234.567,89` dan tanggal `31/12/2025`. Bisa diubah manual.
- **Filter** per tanggal, produk, lokasi, dan kolom lain.
- **Segmen**: simpan kombinasi filter, atau buat otomatis satu segmen untuk tiap nilai di sebuah kolom.
- **Graf kemiripan**: titik terhubung kalau polanya mirip, lengkap dengan alasannya.
- **Graf hubungan**: menghubungkan nilai dari kolom berbeda yang muncul di baris yang sama.
- **Bandingkan segmen**, lihat tabel, dan unduh hasil filter sebagai CSV.

## Cara membaca graf kemiripan

Misalnya titiknya adalah produk. Untuk tiap produk, aplikasi menghitung sebaran penjualannya di kota, channel, bulan,
dan seterusnya, lalu membandingkannya dengan sebaran seluruh data. Dua produk terhubung kalau penyimpangannya searah,
misalnya sama-sama lebih laku di Medan dibanding rata-rata.

Tiap titik memilih maksimal 3 hubungan terkuatnya. Kemiripan menunjukkan pola yang sama, bukan sebab-akibat.

## Penyimpanan

Hanya definisi segmen yang disimpan, di `localStorage` browser. Isi file tidak disimpan, jadi perlu di-upload lagi
setelah halaman dimuat ulang. Segmen muncul kembali untuk file dengan nama kolom yang sama.

## Perintah lain

```bash
npm test         # jalankan test
npm run build    # hasil siap pasang di folder dist
```
