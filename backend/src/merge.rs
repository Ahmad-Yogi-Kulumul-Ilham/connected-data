//! Menggabungkan beberapa sheet jadi satu, misalnya laporan bulanan.

use crate::cell::{Cell, RawTable};
use crate::dataset::{ColumnType, Dataset};
use crate::parse::Sheet;
use std::collections::{HashMap, HashSet};

/// Kolom tambahan yang mencatat asal tiap baris.
pub const SOURCE: &str = "Asal file";
const MAX_ROWS: usize = 1_000_000;

pub struct Part {
    /// Nama file, atau file dan sheet.
    pub label: String,
    pub table: RawTable,
    pub overrides: Vec<Option<ColumnType>>,
}

/// `Kota`, `kota`, dan ` KOTA ` dianggap kolom yang sama.
fn key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

pub fn is_source(name: &str) -> bool {
    key(name) == key(SOURCE)
}

fn unique(label: &str, used: &mut HashSet<String>) -> String {
    let names = (1..).map(|n| if n == 1 { label.to_owned() } else { format!("{label} ({n})") });
    names.into_iter().find(|name| used.insert(name.clone())).unwrap_or_default()
}

/// Tiap bagian dibaca dengan format tanggal dan angkanya sendiri, baru disatukan.
/// Sel yang tidak terbaca dibawa apa adanya supaya tetap dilaporkan.
fn readable(part: &Part) -> Vec<Vec<Cell>> {
    let mut rows = Dataset::build(&part.table, &part.overrides).rows;
    for (row, raw) in rows.iter_mut().zip(&part.table.rows) {
        for (cell, raw) in row.iter_mut().zip(raw) {
            if cell.is_empty() && raw.is_filled() {
                *cell = raw.clone();
            }
        }
    }
    rows
}

pub fn merge(parts: &[Part]) -> Result<Sheet, String> {
    if parts.len() < 2 {
        return Err("Pilih minimal dua file untuk digabungkan.".into());
    }
    if parts.iter().map(|p| p.table.rows.len()).sum::<usize>() > MAX_ROWS {
        return Err("Hasil gabungannya terlalu besar. Maksimal 1 juta baris.".into());
    }

    let mut headers: Vec<String> = Vec::new();
    let mut overrides: Vec<Option<ColumnType>> = Vec::new();
    // Bisa lebih dari satu kolom kalau sebuah file punya `Kota` dan `kota` sekaligus.
    let mut similar: HashMap<String, Vec<usize>> = HashMap::new();
    let mut places: Vec<Vec<usize>> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let names = &part.table.headers;
        let mut place: Vec<Option<usize>> = vec![None; names.len()];
        let mut taken = HashSet::new();
        // Nama yang persis sama didahulukan, baru yang hanya beda huruf besar atau spasi.
        for exact in [true, false] {
            for (at, name) in place.iter_mut().zip(names).filter(|(at, _)| at.is_none()) {
                let candidates = similar.get(&key(name)).into_iter().flatten();
                *at = candidates.copied().find(|c| (!exact || headers[*c] == *name) && !taken.contains(c));
                taken.extend(*at);
            }
        }
        if i > 0 && !place.iter().zip(names).any(|(at, name)| at.is_some() && !is_source(name)) {
            return Err(format!("“{}” tidak punya kolom yang sama dengan file lainnya.", part.label));
        }
        let place: Vec<usize> = place
            .into_iter()
            .zip(names)
            .map(|(at, name)| {
                at.unwrap_or_else(|| {
                    headers.push(name.clone());
                    overrides.push(None);
                    similar.entry(key(name)).or_default().push(headers.len() - 1);
                    headers.len() - 1
                })
            })
            .collect();
        for (&at, kind) in place.iter().zip(&part.overrides) {
            overrides[at] = overrides[at].or(*kind);
        }
        places.push(place);
    }
    let source = headers.iter().position(|h| is_source(h)).unwrap_or_else(|| {
        headers.push(SOURCE.into());
        overrides.push(None);
        headers.len() - 1
    });

    let mut used = HashSet::new();
    let mut rows = Vec::new();
    for (part, place) in parts.iter().zip(&places) {
        let label = unique(&part.label, &mut used);
        for cells in readable(part) {
            let mut row = vec![Cell::Empty; headers.len()];
            for (cell, &at) in cells.into_iter().zip(place) {
                row[at] = cell;
            }
            // File yang sudah hasil gabungan tetap memakai catatan asalnya.
            if row[source].is_empty() {
                row[source] = Cell::Text(label.clone());
            }
            rows.push(row);
        }
    }
    Ok(Sheet { name: "Gabungan".into(), table: RawTable { headers, rows }, overrides })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;

    fn part(label: &str, text: &str) -> Part {
        Part { label: label.into(), table: table(text), overrides: Vec::new() }
    }

    #[test]
    fn kolom_dicocokkan_dari_namanya() {
        let merged = merge(&[part("Jan", "Kota|Qty\nMedan|#1"), part("Feb", "qty| KOTA |Promo\n#2|Solo|Ya")]).unwrap();
        assert_eq!(merged.table.headers, ["Kota", "Qty", "Promo", "Asal file"]);
        assert_eq!(merged.table.rows[0], ["Medan".into(), 1.0.into(), Cell::Empty, "Jan".into()]);
        assert_eq!(merged.table.rows[1], ["Solo".into(), 2.0.into(), "Ya".into(), "Feb".into()]);
    }

    #[test]
    fn tiap_file_dibaca_dengan_formatnya_sendiri() {
        let indonesia = part("A", "Tanggal|Harga\n01/02/2025|1.500\n25/02/2025|1.234.567,5");
        let amerika = part("B", "Tanggal|Harga\n01/02/2025|1,500\n01/25/2025|1,234,567.5");
        let merged = merge(&[indonesia, amerika]).unwrap();
        let dates: Vec<_> = merged.table.rows.iter().map(|r| r[0].label()).collect();
        assert_eq!(dates, ["2025-02-01", "2025-02-25", "2025-01-02", "2025-01-25"]);
        assert!(merged.table.rows.iter().step_by(2).all(|r| r[1] == Cell::Number(1500.0)));
    }

    #[test]
    fn asal_file_unik_dan_bertahan_saat_digabung_lagi() {
        let first = merge(&[part("Lap", "Kota\nMedan"), part("Lap", "Kota\nSolo")]).unwrap();
        let again = Part { label: "Gabungan".into(), table: first.table, overrides: first.overrides };
        let merged = merge(&[again, part("Mar", "Kota\nPadang")]).unwrap();
        let sources: Vec<_> = merged.table.rows.iter().map(|r| r[1].label()).collect();
        assert_eq!(sources, ["Lap", "Lap (2)", "Mar"]);
        assert_eq!(merged.table.headers.len(), 2);
    }

    #[test]
    fn sel_rusak_dan_tipe_pilihan_ikut_terbawa() {
        let numbers = (1..20).map(|n| format!("{n}|x")).collect::<Vec<_>>().join("\n");
        let mut first = part("A", &format!("Qty|Kode\nrusak|1\n{numbers}"));
        first.overrides = vec![None, Some(ColumnType::Text)];
        let merged = merge(&[first, part("B", "Qty|Kode\n#5|y")]).unwrap();
        assert_eq!(merged.table.rows[0][0], Cell::from("rusak"));
        assert_eq!(merged.overrides, [None, Some(ColumnType::Text), None]);
    }

    #[test]
    fn kolom_mirip_di_satu_file_tidak_tertimpa() {
        let merged = merge(&[part("A", "Kota|kota\nMedan|Solo"), part("B", "kota|Kota\nPadang|Bogor")]).unwrap();
        assert_eq!(merged.table.headers, ["Kota", "kota", "Asal file"]);
        assert_eq!(merged.table.rows[1][..2], ["Bogor".into(), "Padang".into()]);
    }

    #[test]
    fn menolak_file_yang_tidak_berhubungan() {
        let message = merge(&[part("A", "Kota\nMedan"), part("B", "Nama\nBudi")]).err().unwrap();
        assert!(message.contains("“B” tidak punya kolom yang sama"));
        assert!(merge(&[part("A", "Kota\nMedan")]).is_err());
    }
}
