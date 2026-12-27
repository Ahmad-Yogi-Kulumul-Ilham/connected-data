//! Mengubah baris data menjadi file unduhan.

use crate::cell::Cell;
use crate::dataset::{Column, ColumnType, Dataset};
use crate::error::{AppError, Result};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, XlsxError};

/// Batas Excel, termasuk satu baris untuk header.
const EXCEL_ROWS: usize = 1_048_576;
/// Lebar kolom cukup dikira-kira dari baris awal.
const WIDTH_SAMPLE: usize = 200;

pub fn csv(data: &Dataset, rows: &[usize]) -> Result<Vec<u8>> {
    let failed = |e: csv::Error| AppError::Internal(e.to_string());
    // BOM membuat Excel membaca huruf non-ASCII dengan benar.
    let mut writer = csv::Writer::from_writer("\u{feff}".as_bytes().to_vec());
    writer.write_record(data.columns.iter().map(|c| safe_text(&c.name))).map_err(failed)?;
    for &r in rows {
        let cells = data.rows[r].iter().map(|cell| match cell {
            Cell::Text(s) => safe_text(s),
            other => other.label(),
        });
        writer.write_record(cells).map_err(failed)?;
    }
    writer.into_inner().map_err(|e| AppError::Internal(e.to_string()))
}

/// Mencegah teks seperti `=HYPERLINK(...)` dijalankan saat CSV dibuka di Excel.
fn safe_text(text: &str) -> String {
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text.to_owned() }
}

impl From<XlsxError> for AppError {
    fn from(error: XlsxError) -> Self {
        match error {
            XlsxError::MaxStringLengthExceeded | XlsxError::RowColumnLimitError => too_big(),
            other => AppError::Internal(other.to_string()),
        }
    }
}

fn too_big() -> AppError {
    AppError::Invalid("Data ini melebihi batas Excel. Persempit dengan filter, atau unduh sebagai CSV.".into())
}

fn number_format(data: &Dataset, rows: &[usize], column: &Column) -> Format {
    let whole = rows.iter().filter_map(|&r| data.rows[r][column.index].number()).all(|n| n.fract() == 0.0);
    Format::new().set_num_format(if whole { "#,##0" } else { "#,##0.00" })
}

fn width(data: &Dataset, rows: &[usize], column: &Column) -> f64 {
    let cells = rows.iter().take(WIDTH_SAMPLE).map(|&r| data.rows[r][column.index].label().chars().count());
    let widest = cells.chain([column.name.chars().count()]).max().unwrap_or(0);
    // Tambahan untuk pemisah ribuan dan tombol filter.
    (widest + 4).clamp(10, 50) as f64
}

/// Tanggal dan angka tetap jadi tanggal dan angka di Excel. Teks tidak pernah dijalankan sebagai rumus.
pub fn xlsx(data: &Dataset, rows: &[usize]) -> Result<Vec<u8>> {
    if rows.len() >= EXCEL_ROWS || data.columns.len() > usize::from(u16::MAX) {
        return Err(too_big());
    }
    let (header, date) = (Format::new().set_bold(), Format::new().set_num_format("dd/mm/yyyy"));
    let mut book = Workbook::new();
    let sheet = book.add_worksheet().set_name("Data")?;
    for column in &data.columns {
        let at = column.index as u16;
        sheet.write_string_with_format(0, at, &column.name, &header)?;
        sheet.set_column_width(at, width(data, rows, column))?;
        let number = number_format(data, rows, column);
        for (line, &r) in (1..).zip(rows) {
            match &data.rows[r][column.index] {
                Cell::Empty => {}
                Cell::Number(n) => {
                    sheet.write_number_with_format(line, at, *n, &number)?;
                }
                Cell::Text(s) => match ExcelDateTime::parse_from_str(s) {
                    Ok(day) if column.kind == ColumnType::Date => {
                        sheet.write_datetime_with_format(line, at, &day, &date)?;
                    }
                    // Termasuk tanggal sebelum 1900, yang tidak dikenal Excel.
                    _ => {
                        sheet.write_string(line, at, s)?;
                    }
                },
            }
        }
    }
    sheet.set_freeze_panes(1, 0)?;
    if let Some(last) = data.columns.len().checked_sub(1) {
        sheet.autofilter(0, 0, rows.len() as u32, last as u16)?;
    }
    Ok(book.save_to_buffer()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;
    use crate::parse::parse_file;

    #[test]
    fn csv_aman_dari_rumus() {
        let data = Dataset::build(&table("Nama|Nilai\n=1+1|#-5\na,b|"), &[]);
        let bytes = csv(&data, &data.all_rows()).unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "\u{feff}Nama,Nilai\n'=1+1,-5\n\"a,b\",\n");
    }

    #[test]
    fn excel_bisa_dibaca_lagi_dengan_tipe_yang_sama() {
        let raw = table("Tanggal|Kota|Qty\n2025-01-05|Medan|#1\n2025-02-05|=1+1|#2.5\n1850-03-05||#-10\n|Solo|");
        let data = Dataset::build(&raw, &[]);
        let sheets = parse_file("unduhan.xlsx", xlsx(&data, &[2, 1, 0]).unwrap()).unwrap();
        assert_eq!(sheets[0].table.headers, ["Tanggal", "Kota", "Qty"]);
        assert_eq!(sheets[0].table.rows, [data.rows[2].clone(), data.rows[1].clone(), data.rows[0].clone()]);
    }

    #[test]
    fn excel_menolak_isi_yang_terlalu_panjang() {
        let data = Dataset::build(&table(&format!("Catatan\n{}", "x".repeat(40_000))), &[]);
        assert!(matches!(xlsx(&data, &[0]), Err(AppError::Invalid(_))));
    }
}
