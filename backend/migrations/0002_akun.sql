CREATE TABLE users (
  id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name VARCHAR(40) CHARACTER SET ascii NOT NULL,
  password_hash VARCHAR(255) CHARACTER SET ascii NOT NULL,
  is_admin BOOLEAN NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY users_name (name)
) DEFAULT CHARSET = utf8mb4;

-- Yang disimpan hanya hash tokennya, jadi isi tabel ini tidak bisa dipakai untuk masuk.
CREATE TABLE sessions (
  token_hash CHAR(64) CHARACTER SET ascii NOT NULL PRIMARY KEY,
  user_id BIGINT UNSIGNED NOT NULL,
  expires_at TIMESTAMP NOT NULL,
  CONSTRAINT sessions_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE
) DEFAULT CHARSET = utf8mb4;

-- NULL berarti dibuat sebelum ada login. Pemiliknya jadi akun pertama.
ALTER TABLE uploads
  ADD user_id BIGINT UNSIGNED NULL,
  ADD CONSTRAINT uploads_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE;

ALTER TABLE segments
  ADD user_id BIGINT UNSIGNED NULL,
  ADD CONSTRAINT segments_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE;
