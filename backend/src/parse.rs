//! Membaca file CSV dan Excel menjadi tabel mentah.

use crate::cell::{Cell, RawTable};
use crate::dataset::ColumnType;
use calamine::{Data, Reader, open_workbook_auto_from_rs};
use std::collections::HashSet;
use std::io::Cursor;

#[derive(Debug)]
pub struct Sheet {
    pub name: String,
    pub table: RawTable,
    /// Tipe kolom yang sudah dipilih pengguna; kosong berarti ditebak dari isinya.
    pub overrides: Vec<Option<ColumnType>>,
}

impl Sheet {
    pub fn new(name: impl Into<String>, table: RawTable) -> Self {
        Sheet { name: name.into(), table, overrides: Vec::new() }
    }
}

const HEADER_SEARCH_ROWS: usize = 15;
const TEXT_FORMATS: [&str; 3] = ["csv", "tsv", "txt"];
const EXCEL_FORMATS: [&str; 4] = ["xlsx", "xls", "xlsm", "xlsb"];

/// Laporan Excel sering diawali judul atau baris kosong. Header dianggap baris pertama
/// yang terisi minimal 60% dari baris terlebar.
fn to_table(grid: Vec<Vec<Cell>>) -> RawTable {
    let filled: Vec<usize> = grid.iter().map(|row| row.iter().filter(|c| c.is_filled()).count()).collect();
    let widest = filled.iter().copied().max().unwrap_or(0);
    if widest == 0 {
        return RawTable::default();
    }
    let header_at = filled
        .iter()
        .take(HEADER_SEARCH_ROWS)
        .position(|&n| n * 10 >= widest * 6)
        .or_else(|| filled.iter().position(|&n| n > 0))
        .unwrap_or(0);
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    let mut grid = grid.into_iter().zip(filled).skip(header_at);
    let header = grid.next().map(|(row, _)| row).unwrap_or_default();
    let body: Vec<Vec<Cell>> = grid.filter(|(_, n)| *n > 0).map(|(row, _)| row).collect();

    let has = |row: &Vec<Cell>, i: usize| row.get(i).is_some_and(Cell::is_filled);
    let keep: Vec<usize> = (0..width).filter(|&i| has(&header, i) || body.iter().any(|row| has(row, i))).collect();

    let mut used = HashSet::new();
    let headers = keep
        .iter()
        .map(|&i| {
            let base = match header.get(i) {
                Some(cell) if cell.is_filled() => cell.label(),
                _ => format!("Kolom {}", i + 1),
            };
            let mut name = base.clone();
            let mut n = 2;
            while !used.insert(name.clone()) {
                name = format!("{base} ({n})");
                n += 1;
            }
            name
        })
        .collect();
    let rows = body
        .into_iter()
        .map(|mut row| keep.iter().map(|&i| row.get_mut(i).map(std::mem::take).unwrap_or_default()).collect())
        .collect();
    RawTable { headers, rows }
}

fn decode(bytes: &[u8]) -> String {
    // `decode` mengenali BOM UTF-8 dan UTF-16. Tanpa BOM, file non-UTF-8 dianggap dari Windows.
    let (text, _, broken) = encoding_rs::UTF_8.decode(bytes);
    if broken { encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned() } else { text.into_owned() }
}

fn detect_delimiter(text: &str) -> u8 {
    let count = |line: &str, delimiter: char| {
        let mut quoted = false;
        line.chars()
            .filter(|&c| {
                quoted ^= c == '"';
                !quoted && c == delimiter
            })
            .count()
    };
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(20).collect();
    // Koma juga dipakai sebagai desimal, jadi pemisah yang muncul di lebih banyak baris yang menang.
    [';', '\t', '|', ',']
        .into_iter()
        .max_by_key(|&d| {
            let counts: Vec<usize> = lines.iter().map(|l| count(l, d)).filter(|&n| n > 0).collect();
            let most = counts.iter().copied().max().unwrap_or(0);
            (counts.iter().filter(|&&n| n == most).count(), most)
        })
        .map_or(b',', |d| d as u8)
}

fn parse_csv(bytes: &[u8]) -> Result<RawTable, String> {
    let text = decode(bytes);
    // Baris `sep=;` ditulis Excel sebagai petunjuk pemisah, bukan data.
    let hint = text.lines().next().and_then(|l| l.trim_end().strip_prefix("sep=")).filter(|s| s.len() == 1);
    let (delimiter, body) = match hint {
        Some(s) => (s.as_bytes()[0], text.split_once('\n').map_or("", |(_, rest)| rest)),
        None => (detect_delimiter(&text), text.as_str()),
    };
    let mut reader =
        csv::ReaderBuilder::new().delimiter(delimiter).flexible(true).has_headers(false).from_reader(body.as_bytes());
    let grid = reader
        .records()
        .map(|record| {
            let cell = |s: &str| if s.trim().is_empty() { Cell::Empty } else { Cell::from(s) };
            record.map(|r| r.iter().map(cell).collect()).map_err(|_| "File CSV ini tidak bisa dibaca.".to_owned())
        })
        .collect::<Result<_, _>>()?;
    Ok(to_table(grid))
}

fn excel_cell(data: &Data) -> Cell {
    match data {
        Data::Int(n) => Cell::Number(*n as f64),
        Data::Float(n) => Cell::Number(*n),
        Data::String(s) => Cell::Text(s.clone()),
        Data::Bool(yes) => Cell::from(if *yes { "Ya" } else { "Tidak" }),
        Data::DateTime(value) => match value.as_datetime() {
            // Di bawah 1 berarti jam saja, tanpa tanggal.
            Some(at) if value.as_f64() < 1.0 => Cell::Text(at.format("%H:%M").to_string()),
            Some(at) => Cell::Text(at.format("%Y-%m-%d").to_string()),
            None => Cell::Number(value.as_f64()),
        },
        Data::DateTimeIso(s) | Data::DurationIso(s) => Cell::Text(s.clone()),
        _ => Cell::Empty,
    }
}

fn parse_workbook(bytes: Vec<u8>) -> Result<Vec<Sheet>, String> {
    let broken = |_| "File Excel ini rusak atau dikunci password.".to_owned();
    let mut book = open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(broken)?;
    let names = book.sheet_names().to_vec();
    names
        .into_iter()
        .map(|name| {
            let range = book.worksheet_range(&name).map_err(broken)?;
            let grid = range.rows().map(|row| row.iter().map(excel_cell).collect()).collect();
            Ok(Sheet::new(name, to_table(grid)))
        })
        .collect()
}

/// Sheet yang berisi data; pesan kesalahannya untuk ditampilkan ke pengguna.
pub fn parse_file(file_name: &str, bytes: Vec<u8>) -> Result<Vec<Sheet>, String> {
    let extension = file_name.rsplit('.').next().unwrap_or("").to_lowercase();
    let mut sheets = if TEXT_FORMATS.contains(&extension.as_str()) {
        vec![Sheet::new("Data", parse_csv(&bytes)?)]
    } else if EXCEL_FORMATS.contains(&extension.as_str()) {
        parse_workbook(bytes)?
    } else {
        return Err("Format file belum didukung. Pakai file .xlsx, .xls, atau .csv.".into());
    };
    sheets.retain(|sheet| !sheet.table.rows.is_empty());
    if sheets.is_empty() {
        return Err("File ini tidak berisi baris data. Cek lagi isi file atau sheet-nya.".into());
    }
    Ok(sheets)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(row: &[Cell]) -> Vec<String> {
        row.iter().map(Cell::label).collect()
    }

    #[test]
    fn melewati_judul_laporan() {
        let table = parse_csv(b"Laporan Penjualan\n\nKota;Produk;Qty\nMedan;Kopi;2\n;;\n").unwrap();
        assert_eq!(table.headers, ["Kota", "Produk", "Qty"]);
        assert_eq!(table.rows.len(), 1);
    }

    #[test]
    fn header_kosong_dan_kembar() {
        assert_eq!(parse_csv(b"A,A,,B\n1,2,3,4").unwrap().headers, ["A", "A (2)", "Kolom 3", "B"]);
    }

    #[test]
    fn pemisah_dan_tanda_kutip() {
        let table = parse_csv(b"sep=;\r\nKota;Penjualan\r\nMedan;1.500,5\r\n\"Kota; Baru\";2\r\n").unwrap();
        assert_eq!(texts(&table.rows[0]), ["Medan", "1.500,5"]);
        assert_eq!(texts(&table.rows[1]), ["Kota; Baru", "2"]);
        // Desimal koma tidak boleh dikira pemisah kolom.
        let table = parse_csv(b"Kota;Harga;Diskon\nMedan;1,5;2,5\nSolo;3,5;4,5").unwrap();
        assert_eq!(texts(&table.rows[1]), ["Solo", "3,5", "4,5"]);
    }

    #[test]
    fn encoding() {
        assert_eq!(parse_csv("\u{feff}Kota,Qty\nMedan,1".as_bytes()).unwrap().headers[0], "Kota");
        assert_eq!(texts(&parse_csv(b"Nama,Qty\nCaf\xe9,1").unwrap().rows[0])[0], "Café");
    }

    #[test]
    fn pesan_kesalahan() {
        assert!(parse_file("a.pdf", vec![]).unwrap_err().contains("belum didukung"));
        assert!(parse_file("a.csv", vec![]).unwrap_err().contains("tidak berisi"));
        assert!(parse_file("a.xlsx", b"bukan excel".to_vec()).unwrap_err().contains("rusak"));
    }

    #[test]
    fn excel_dan_tanggalnya() {
        for (name, bytes) in [
            ("contoh.xlsx", include_bytes!("../tests/contoh.xlsx").to_vec()),
            ("contoh.xls", include_bytes!("../tests/contoh.xls").to_vec()),
        ] {
            let sheets = parse_file(name, bytes).unwrap();
            assert_eq!(sheets.len(), 1, "sheet kosong dilewati: {name}");
            let rows = &sheets[0].table.rows;
            assert_eq!(rows[0], [Cell::from("2025-01-31"), "Medan".into(), 3.0.into()], "{name}");
            assert_eq!(rows[1], [Cell::from("2025-02-01"), "Solo".into(), 4.0.into()], "{name}");
        }
    }
}
