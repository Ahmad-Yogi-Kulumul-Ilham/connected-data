use serde::{Deserialize, Serialize};

/// Satu sel. Tanggal disimpan sebagai teks `YYYY-MM-DD` supaya bisa dibandingkan langsung.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Cell {
    #[default]
    Empty,
    Number(f64),
    Text(String),
}

impl Cell {
    pub fn is_empty(&self) -> bool {
        matches!(self, Cell::Empty)
    }

    /// Terisi sesuatu selain spasi.
    pub fn is_filled(&self) -> bool {
        match self {
            Cell::Empty => false,
            Cell::Number(_) => true,
            Cell::Text(s) => !s.trim().is_empty(),
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Cell::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Cell::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// Teks dengan spasi yang dirapikan; string kosong untuk sel kosong.
    pub fn label(&self) -> String {
        match self {
            Cell::Empty => String::new(),
            Cell::Number(n) => n.to_string(),
            Cell::Text(s) => s.split_whitespace().collect::<Vec<_>>().join(" "),
        }
    }
}

impl From<&str> for Cell {
    fn from(s: &str) -> Self {
        Cell::Text(s.to_owned())
    }
}

impl From<f64> for Cell {
    fn from(n: f64) -> Self {
        Cell::Number(n)
    }
}

/// Isi satu sheet sebelum tipe kolom ditentukan.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}
