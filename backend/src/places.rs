//! Mencari letak nama lokasi di peta, tanpa layanan dari luar.

use crate::analysis::{MeasureInput, category, filtered};
use crate::dataset::{Column, ColumnType, Dataset, is_location};
use crate::error::Result;
use crate::filter::Filters;
use crate::measure::Tally;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Lintang dan bujur.
type Position = (f64, f64);

#[derive(Default)]
struct Gazetteer {
    places: HashMap<String, Position>,
    /// Terpisah karena banyak kabupaten bernama sama dengan kotanya.
    regencies: HashMap<String, Position>,
}

/// Dibuat oleh frontend/scripts/tempat.mjs. Baris yang lebih atas menang kalau namanya sama.
static GAZETTEER: LazyLock<Gazetteer> = LazyLock::new(|| {
    let mut found = Gazetteer::default();
    for line in include_str!("../data/tempat.csv").lines().skip(1) {
        let mut parts = line.split(',');
        let (Some(kind), Some(name), Some(lat), Some(lon)) = (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let (Ok(lat), Ok(lon)) = (lat.parse(), lon.parse()) else { continue };
        if kind == "kabupaten" {
            found.regencies.entry(key(name)).or_insert((lat, lon));
        }
        found.places.entry(key(name)).or_insert((lat, lon));
    }
    found
});

static REGENCY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^kab(upaten)?\b[.:\s]*").expect("regex valid"));
static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(kota administrasi|kotamadya|kota|provinsi|propinsi|prov|pulau|cabang|cab|toko|gudang|outlet|kantor|area|wilayah|regional|region|store|branch)\b[.:\s-]*",
    )
    .expect("regex valid")
});

/// `Bandar Lampung` dan `Bandarlampung`, `Sumatera` dan `Sumatra`, `Jogja` dan `Yogya` dianggap sama.
fn key(name: &str) -> String {
    let letters: String = name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    letters.replace("sumatera", "sumatra").replace("jogja", "yogya")
}

fn lookup(name: &str) -> Option<Position> {
    let mut name = name.trim();
    loop {
        if let Some(at) = GAZETTEER.places.get(&key(name)) {
            return Some(*at);
        }
        if let Some(prefix) = REGENCY.find(name) {
            let rest = &name[prefix.end()..];
            return GAZETTEER.regencies.get(&key(rest)).copied().or_else(|| lookup(rest));
        }
        name = &name[PREFIX.find(name)?.end()..];
    }
}

/// Nama utuh dulu, lalu bagian-bagiannya, misalnya `Medan, Sumatera Utara`.
fn locate(name: &str) -> Option<Position> {
    let name = name.to_lowercase();
    lookup(&name).or_else(|| name.split([',', '/', '(', ')', '-', '–']).find_map(lookup))
}

/// Kolom lintang dan bujur di data, kalau ada.
fn coordinate_columns(data: &Dataset) -> Option<(usize, usize)> {
    let find = |names: &[&str]| {
        data.columns.iter().find(|c| c.kind == ColumnType::Number && names.contains(&key(&c.name).as_str()))
    };
    let lat = find(&["lat", "latitude", "lintang", "garislintang"])?;
    let lon = find(&["lon", "lng", "long", "longitude", "bujur", "garisbujur"])?;
    Some((lat.index, lon.index))
}

/// Baris dengan nilai yang sama harus berdekatan (dalam derajat), supaya produk yang dijual
/// di banyak kota tidak dikira sebuah tempat.
const MAX_SPREAD: f64 = 1.0;

#[derive(Clone, Copy)]
struct Area {
    min: Position,
    max: Position,
}

impl Area {
    fn center(&self) -> Option<Position> {
        let (height, width) = (self.max.0 - self.min.0, self.max.1 - self.min.1);
        (height <= MAX_SPREAD && width <= MAX_SPREAD).then_some((self.min.0 + height / 2.0, self.min.1 + width / 2.0))
    }
}

/// Letak tiap nilai di sebuah kolom. Koordinat dari data didahulukan.
fn positions<'a>(data: &'a Dataset, column: &Column) -> HashMap<&'a str, Option<Position>> {
    let coordinates = coordinate_columns(data);
    let mut areas: HashMap<&str, Option<Area>> = HashMap::new();
    for row in &data.rows {
        let Some(name) = row[column.index].text() else { continue };
        let area = areas.entry(name).or_default();
        let Some((lat, lon)) = coordinates.and_then(|(lat, lon)| Some((row[lat].number()?, row[lon].number()?))) else {
            continue;
        };
        // 0,0 biasanya berarti belum diisi.
        if lat.abs() > 90.0 || lon.abs() > 180.0 || (lat, lon) == (0.0, 0.0) {
            continue;
        }
        let known = area.get_or_insert(Area { min: (lat, lon), max: (lat, lon) });
        known.min = (known.min.0.min(lat), known.min.1.min(lon));
        known.max = (known.max.0.max(lat), known.max.1.max(lon));
    }
    areas.into_iter().map(|(name, area)| (name, area.and_then(|a| a.center()).or_else(|| locate(name)))).collect()
}

#[derive(Deserialize)]
pub struct PlacesQuery {
    filters: Filters,
    measure: MeasureInput,
    /// Kosong berarti dipilihkan kolom yang paling banyak dikenali.
    column: Option<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Place {
    name: String,
    rows: usize,
    amount: f64,
    /// Lintang dan bujur; kosong kalau tidak dikenali.
    at: Option<Position>,
}

#[derive(Debug, Serialize)]
pub struct Places {
    column: String,
    places: Vec<Place>,
    /// Jumlah lokasi sebelum dipotong.
    total: usize,
}

const MAX_PLACES: usize = 1000;

impl PlacesQuery {
    pub fn run(&self, data: &Dataset) -> Result<Option<Places>> {
        let measure = self.measure.resolve(data)?;
        let rows = filtered(data, &self.filters)?;
        let (column, positions) = match &self.column {
            Some(name) => {
                let column = category(data, name)?;
                (column, positions(data, column))
            }
            None => {
                let candidates = data.dimensions().into_iter().rev().map(|c| (c, positions(data, c)));
                let score = |(column, found): &(&Column, HashMap<&str, Option<Position>>)| {
                    let known = found.values().flatten().count();
                    (known * 2 >= found.len(), is_location(column), known)
                };
                match candidates.max_by_key(score) {
                    Some(best) => best,
                    None => return Ok(None),
                }
            }
        };
        let mut groups: HashMap<&str, Tally> = HashMap::new();
        for r in rows {
            if let Some(name) = data.rows[r][column.index].text() {
                groups.entry(name).or_default().add(data, r, measure);
            }
        }
        let mut places: Vec<Place> = groups
            .into_iter()
            .map(|(name, tally)| Place {
                name: name.to_owned(),
                rows: tally.rows,
                amount: tally.amount(measure),
                at: positions.get(name).copied().flatten(),
            })
            .collect();
        places.sort_by(|a, b| b.amount.total_cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));
        let total = places.len();
        places.truncate(MAX_PLACES);
        Ok(Some(Places { column: column.name.clone(), places, total }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;

    fn close(name: &str, lat: f64, lon: f64) {
        let at = locate(name).unwrap_or_else(|| panic!("{name} tidak dikenali"));
        assert!((at.0 - lat).abs() < 0.3 && (at.1 - lon).abs() < 0.3, "{name}: {at:?}");
    }

    #[test]
    fn mengenali_berbagai_penulisan() {
        close("Medan", 3.58, 98.67);
        close("KOTA MEDAN", 3.58, 98.67);
        close("Cabang Medan", 3.58, 98.67);
        close("Medan, Sumatera Utara", 3.58, 98.67);
        close("Toko Maju - Bandung", -6.92, 107.61);
        close("Bandar Lampung", -5.43, 105.26);
        close("Jogja", -7.80, 110.37);
        close("Prov. Jawa Barat", -6.75, 107.5);
        close("jabar", -6.75, 107.5);
        close("Jepang", 36.6, 137.9);
    }

    #[test]
    fn kabupaten_dan_kota_dibedakan() {
        let (city, regency) = (locate("Kota Malang").unwrap(), locate("Kab. Malang").unwrap());
        assert_ne!(city, regency);
        assert_eq!(locate("Malang"), Some(city));
        assert_eq!(locate("Kabupaten Malang"), Some(regency));
    }

    #[test]
    fn yang_bukan_tempat_tidak_dipaksakan() {
        for name in ["Online", "Kopi Susu", "", "Toko", "Cabang 1", "-"] {
            assert_eq!(locate(name), None, "{name}");
        }
    }

    #[test]
    fn semua_provinsi_dikenali() {
        for name in [
            "Aceh",
            "Sumatera Utara",
            "Sumatera Barat",
            "Riau",
            "Kepulauan Riau",
            "Jambi",
            "Bengkulu",
            "Sumatera Selatan",
            "Kepulauan Bangka Belitung",
            "Lampung",
            "Banten",
            "DKI Jakarta",
            "Jawa Barat",
            "Jawa Tengah",
            "DI Yogyakarta",
            "Jawa Timur",
            "Bali",
            "Nusa Tenggara Barat",
            "Nusa Tenggara Timur",
            "Kalimantan Barat",
            "Kalimantan Tengah",
            "Kalimantan Selatan",
            "Kalimantan Timur",
            "Kalimantan Utara",
            "Sulawesi Utara",
            "Gorontalo",
            "Sulawesi Tengah",
            "Sulawesi Barat",
            "Sulawesi Selatan",
            "Sulawesi Tenggara",
            "Maluku",
            "Maluku Utara",
            "Papua",
            "Papua Barat",
            "Papua Barat Daya",
            "Papua Tengah",
            "Papua Pegunungan",
            "Papua Selatan",
        ] {
            let (lat, lon) = locate(name).unwrap_or_else(|| panic!("{name} tidak dikenali"));
            assert!((-11.5..6.5).contains(&lat) && (94.5..141.5).contains(&lon), "{name}");
        }
    }

    fn run(text: &str, column: &str) -> Places {
        let data = Dataset::build(&table(text), &[]);
        let json = format!(r#"{{"filters":{{}},"measure":{{"column":"Qty","agg":"sum"}},"column":{column}}}"#);
        serde_json::from_str::<PlacesQuery>(&json).unwrap().run(&data).unwrap().unwrap()
    }

    #[test]
    fn kolom_lokasi_dipilih_otomatis() {
        let found = run("Produk|Pulau|Tujuan|Qty\nKopi|Jawa|Solo|#1\nTeh|Jawa|Bogor|#5\nKopi|Jawa|Entah|#2", "null");
        assert_eq!((found.column.as_str(), found.total), ("Tujuan", 3));
        let names: Vec<_> = found.places.iter().map(|p| (p.name.as_str(), p.amount, p.at.is_some())).collect();
        assert_eq!(names, [("Bogor", 5.0, true), ("Entah", 2.0, false), ("Solo", 1.0, true)]);
    }

    #[test]
    fn koordinat_dari_data_didahulukan() {
        let text = "Toko|Produk|Lat|Longitude|Qty
                    Medan|Kopi|#-6.2|#106.8|#1
                    Medan|Teh|#-6.4|#106.8|#1
                    Pusat|Kopi|#1.5|#110|#1
                    Pusat|Kopi|#0|#0|#1
                    Pusat|Teh|#1.5|#110|#1";
        let found = run(text, "\"Toko\"");
        let at: HashMap<_, _> = found.places.iter().map(|p| (p.name.as_str(), p.at.unwrap())).collect();
        assert!((at["Medan"].0 + 6.3).abs() < 1e-9);
        assert_eq!(at["Pusat"], (1.5, 110.0));
        // Produk tersebar di beberapa tempat, jadi bukan sebuah lokasi.
        assert!(run(text, "\"Produk\"").places.iter().all(|p| p.at.is_none()));
    }
}
