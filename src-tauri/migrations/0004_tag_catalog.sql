-- Версия 4: независимый каталог тегов. Имена и палитра хранятся только в ciphertext.
CREATE TABLE tags (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(id) = 32),
    encrypted_payload BLOB NOT NULL CHECK (length(encrypted_payload) > 0),
    payload_version INTEGER NOT NULL CHECK (payload_version = 1),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);
CREATE INDEX idx_tags_sort_order ON tags(sort_order, created_at, id);
