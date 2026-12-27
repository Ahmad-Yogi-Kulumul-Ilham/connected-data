//! Data penjualan karangan untuk mencoba aplikasi. Polanya dibuat supaya ada kelompok yang terlihat.

use crate::cell::{Cell, RawTable};
use chrono::{Days, NaiveDate};

/// Nama, kategori, harga, kelompok selera, dan hari pertama dijual.
const PRODUCTS: [(&str, &str, f64, usize, u64); 18] = [
    ("Kopi Susu", "Minuman", 18000.0, 0, 0),
    ("Kopi Hitam", "Minuman", 12000.0, 0, 0),
    ("Es Teh", "Minuman", 8000.0, 1, 0),
    ("Matcha Latte", "Minuman", 25000.0, 0, 180),
    ("Jus Jeruk", "Minuman", 15000.0, 1, 0),
    ("Croissant", "Roti", 22000.0, 0, 0),
    ("Roti Bakar", "Roti", 16000.0, 2, 0),
    ("Donat", "Roti", 9000.0, 2, 0),
    ("Bagel", "Roti", 24000.0, 0, 0),
    ("Nasi Goreng", "Makanan", 28000.0, 1, 0),
    ("Mie Ayam", "Makanan", 22000.0, 1, 0),
    ("Ayam Geprek", "Makanan", 25000.0, 1, 0),
    ("Rice Bowl", "Makanan", 32000.0, 0, 220),
    ("Soto", "Makanan", 20000.0, 1, 0),
    ("Keripik", "Camilan", 12000.0, 2, 0),
    ("Pisang Goreng", "Camilan", 10000.0, 2, 0),
    ("Cookies", "Camilan", 18000.0, 0, 150),
    ("Martabak Mini", "Camilan", 15000.0, 2, 120),
];
const CITIES: [(&str, &str, [f64; 3]); 9] = [
    ("Jakarta", "Jawa", [9.0, 3.0, 2.0]),
    ("Bandung", "Jawa", [6.0, 2.0, 5.0]),
    ("Surabaya", "Jawa", [3.0, 8.0, 2.0]),
    ("Yogyakarta", "Jawa", [2.0, 5.0, 5.0]),
    ("Semarang", "Jawa", [1.0, 5.0, 3.0]),
    ("Medan", "Sumatra", [2.0, 6.0, 1.0]),
    ("Palembang", "Sumatra", [1.0, 4.0, 2.0]),
    ("Denpasar", "Bali", [6.0, 1.0, 1.0]),
    ("Makassar", "Sulawesi", [1.0, 4.0, 3.0]),
];
const CHANNELS: [(&str, [f64; 3]); 4] = [
    ("Gerai", [4.0, 5.0, 3.0]),
    ("GoFood", [4.0, 3.0, 1.0]),
    ("GrabFood", [3.0, 2.0, 1.0]),
    ("Marketplace", [1.0, 0.3, 4.0]),
];
const ROWS: usize = 2400;

/// Pengacak sederhana (mulberry32) dengan awalan tetap, jadi data contoh selalu sama.
struct Random(u32);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    fn pick<'a, T>(&mut self, items: &'a [T], weight: impl Fn(&T) -> f64) -> &'a T {
        let mut at = self.next() * items.iter().map(&weight).sum::<f64>();
        for item in items {
            at -= weight(item);
            if at < 0.0 {
                return item;
            }
        }
        &items[items.len() - 1]
    }
}

pub fn sample_table() -> RawTable {
    let mut random = Random(20_250_101);
    let start = NaiveDate::from_ymd_opt(2025, 1, 1).expect("tanggal valid");
    let mut rows: Vec<(NaiveDate, Vec<Cell>)> = (0..ROWS)
        .map(|_| {
            let &(product, category, price, taste, first) = random.pick(&PRODUCTS, |p| 40000.0 / p.2);
            let &(city, region, _) = random.pick(&CITIES, |c| c.2[taste]);
            let &(channel, _) = random.pick(&CHANNELS, |c| c.1[taste]);
            // Condong ke akhir periode supaya ada tren naik.
            let day = first + (random.next().powf(0.8) * (365 - first) as f64) as u64;
            let quantity = 1.0 + (random.next() * 12.0).floor();
            let date = start + Days::new(day.min(364));
            let row = vec![
                Cell::Text(date.to_string()),
                product.into(),
                category.into(),
                city.into(),
                region.into(),
                channel.into(),
                quantity.into(),
                (quantity * price).into(),
            ];
            (date, row)
        })
        .collect();
    rows.sort_by_key(|(date, _)| *date);
    RawTable {
        headers: ["Tanggal", "Produk", "Kategori", "Kota", "Wilayah", "Channel", "Jumlah", "Penjualan"]
            .map(str::to_owned)
            .to_vec(),
        rows: rows.into_iter().map(|(_, row)| row).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::Dataset;
    use crate::graph::{basis_candidates, similarity};
    use crate::measure::{Agg, Measure};

    #[test]
    fn data_contoh_menghasilkan_graf_yang_terhubung() {
        let data = Dataset::build(&sample_table(), &[]);
        assert_eq!(data.date().unwrap().name, "Tanggal");
        let product = data.dimensions()[0];
        assert_eq!(product.name, "Produk");
        let measure = Measure { column: None, agg: Agg::Sum };
        let graph = similarity(&data, &data.all_rows(), product, &basis_candidates(&data), measure, 40);
        assert_eq!(graph.nodes.len(), 18);
        assert!(graph.edges.len() > 18);
    }
}
