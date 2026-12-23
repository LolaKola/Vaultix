-- Версия 6: разрешённые browser origins хранятся только в зашифрованном виде.
CREATE TABLE browser_autofill_sites (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(id) = 32),
    encrypted_payload BLOB NOT NULL CHECK (length(encrypted_payload) > 0),
    payload_version INTEGER NOT NULL CHECK (payload_version = 1),
    created_at INTEGER NOT NULL CHECK (created_at > 0),
    updated_at INTEGER NOT NULL CHECK (updated_at >= created_at)
);
CREATE INDEX idx_browser_autofill_sites_created_at
    ON browser_autofill_sites(created_at, id);
