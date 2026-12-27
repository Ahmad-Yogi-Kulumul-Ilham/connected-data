CREATE TABLE uploads (
  id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  file_name VARCHAR(255) NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
) DEFAULT CHARSET = utf8mb4;

-- Satu dataset untuk setiap sheet yang berisi data.
CREATE TABLE datasets (
  id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  upload_id BIGINT UNSIGNED NOT NULL,
  sheet_name VARCHAR(255) NOT NULL,
  row_count INT UNSIGNED NOT NULL,
  -- Hash dari nama-nama kolom. File dengan kolom yang sama berbagi segmen.
  signature CHAR(64) CHARACTER SET ascii NOT NULL,
  CONSTRAINT datasets_upload FOREIGN KEY (upload_id) REFERENCES uploads (id) ON DELETE CASCADE
) DEFAULT CHARSET = utf8mb4;

CREATE TABLE dataset_columns (
  dataset_id BIGINT UNSIGNED NOT NULL,
  position INT UNSIGNED NOT NULL,
  name TEXT NOT NULL,
  -- NULL berarti tipe ditebak dari isinya.
  type_override VARCHAR(16) NULL,
  PRIMARY KEY (dataset_id, position),
  CONSTRAINT columns_dataset FOREIGN KEY (dataset_id) REFERENCES datasets (id) ON DELETE CASCADE
) DEFAULT CHARSET = utf8mb4;

-- Sel disimpan apa adanya supaya tipe kolom bisa diubah tanpa upload ulang.
CREATE TABLE dataset_rows (
  dataset_id BIGINT UNSIGNED NOT NULL,
  position INT UNSIGNED NOT NULL,
  cells JSON NOT NULL,
  PRIMARY KEY (dataset_id, position),
  CONSTRAINT rows_dataset FOREIGN KEY (dataset_id) REFERENCES datasets (id) ON DELETE CASCADE
) DEFAULT CHARSET = utf8mb4;

CREATE TABLE segments (
  id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  signature CHAR(64) CHARACTER SET ascii NOT NULL,
  name VARCHAR(255) NOT NULL,
  filters JSON NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  KEY segments_signature (signature)
) DEFAULT CHARSET = utf8mb4;
