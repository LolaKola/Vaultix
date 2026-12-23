# Vaultix Storage Architecture

## Current implementation

- SQLite is initialized by the Rust backend during Tauri startup.
- The database is stored as `vaultix.sqlite3` in Tauri's application data directory.
- SQLite is bundled with the Rust application; no system SQLite installation is required.
- Schema changes are versioned through SQLite `PRAGMA user_version`.
- Each migration and its version update run in one SQLite transaction.
- The repository validates required tables, schema version and `PRAGMA quick_check(1)`.
- Synchronous SQLite work invoked by IPC runs on Tauri's blocking executor.

## Data model and privacy boundary

The initial schema contains:

- `vault_metadata`: KDF salt and parameters, wrapped master-key bytes, authenticated key-check bytes and timestamps.
- `categories`: category identifier, encrypted payload, payload version and ordering metadata.
- `entries`: entry identifier, encrypted payload, payload version and timestamps.

Names, usernames, website addresses, passwords, notes, category labels and favorite state must be encoded inside the encrypted payload. They must not be added as plaintext SQLite columns.

The database schema does not implement encryption. The current application only creates and validates the schema; it does not insert vault metadata, categories or entries. The cryptographic engine must be completed before any user payload is accepted by the repository.

## Runtime status

- `storageReady = true`: SQLite opened successfully, the expected schema is present and the integrity check passed.
- `exists = false`: no vault metadata row has been created.
- `unlocked = false`: vault unlocking is not implemented.

SQLite readiness must never be interpreted as encryption readiness or production security.

## Operational notes

- The database file and SQLite WAL sidecar files are local application data, not encrypted storage by themselves.
- Random record identifiers and timestamps remain visible to the filesystem/database layer.
- Future backup and restore code must use a consistent SQLite snapshot and must not copy only the main database while an active WAL exists.
- The master password, derived keys and plaintext entry payloads must never be written to logs or persisted by this storage layer.
