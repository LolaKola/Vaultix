-- Начальная схема Vaultix.
-- Пользовательские поля должны попадать в SQLite только внутри authenticated ciphertext.

CREATE TABLE vault_metadata (
    singleton_id INTEGER PRIMARY KEY CHECK (singleton_id = 1),
    format_version INTEGER NOT NULL CHECK (format_version > 0),
    kdf_salt BLOB NOT NULL CHECK (length(kdf_salt) > 0),
    kdf_parameters BLOB NOT NULL CHECK (length(kdf_parameters) > 0),
    wrapped_master_key BLOB NOT NULL CHECK (length(wrapped_master_key) > 0),
    key_check BLOB NOT NULL CHECK (length(key_check) > 0),
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);

CREATE TABLE categories (
    id TEXT PRIMARY KEY NOT NULL,
    encrypted_payload BLOB NOT NULL CHECK (length(encrypted_payload) > 0),
    payload_version INTEGER NOT NULL DEFAULT 1 CHECK (payload_version > 0),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);

CREATE TABLE entries (
    id TEXT PRIMARY KEY NOT NULL,
    encrypted_payload BLOB NOT NULL CHECK (length(encrypted_payload) > 0),
    payload_version INTEGER NOT NULL DEFAULT 1 CHECK (payload_version > 0),
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);

CREATE INDEX idx_entries_updated_at
    ON entries (updated_at DESC);

CREATE INDEX idx_categories_sort_order
    ON categories (sort_order ASC, created_at ASC);
