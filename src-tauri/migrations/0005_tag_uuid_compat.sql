-- Версия 5: поддержка старых UUID тегов длиной 36 символов.
-- Идентификаторы и зашифрованные payload сохраняются без преобразования.
ALTER TABLE tags RENAME TO tags_v4;

CREATE TABLE tags (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(id) IN (32, 36)),
    encrypted_payload BLOB NOT NULL CHECK (length(encrypted_payload) > 0),
    payload_version INTEGER NOT NULL CHECK (payload_version = 1),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);

INSERT INTO tags (
    id, encrypted_payload, payload_version, sort_order, created_at, updated_at
)
SELECT
    id, encrypted_payload, payload_version, sort_order, created_at, updated_at
FROM tags_v4;

DROP TABLE tags_v4;

CREATE INDEX idx_tags_sort_order ON tags(sort_order, created_at, id);
