# Vaultix Storage Architecture

## Encrypted storage v2

- SQLite schema version 2 is applied transactionally through PRAGMA user_version.
- vault_metadata stores the Argon2id salt and fixed KDF parameters, the wrapped Vault Master Key and an authenticated key-check marker.
- entries stores a random 128-bit record ID, record type, wrapped per-record DEK, authenticated ciphertext, payload version and timestamps.
- The JSON payload contains title, username, password, website, notes, category and favorite state. These fields are never stored in plaintext columns.
- record_type remains visible because it is part of the authenticated record context. Record IDs and timestamps are also visible metadata.

## Envelope encryption

1. Argon2id derives a KEK from the master password and vault salt.
2. The KEK decrypts the wrapped Vault Master Key. The master password itself is never persisted.
3. Every credential receives a fresh random 256-bit DEK.
4. XChaCha20-Poly1305 encrypts the serialized record with the DEK.
5. XChaCha20-Poly1305 wraps the DEK with the Vault Master Key.
6. Both encrypted layers use AAD bound to record ID, record type and payload format version.
7. Updating a record verifies its current ciphertext and encrypts the replacement with a new DEK.

The DEK and plaintext serialization buffers use zeroizing memory wrappers. Plaintext is returned to the frontend only through IPC while the vault session is unlocked. Locking the vault clears the master key session and the frontend record store.

## Repository and IPC boundary

- Create, list/search, get, update and delete operations are implemented in the Rust VaultManager.
- SQLite operations use immediate transactions for mutations and a bounded busy timeout.
- Tauri commands move synchronous SQLite/KDF work to spawn_blocking.
- Search decrypts records in the backend and filters fields in memory. No plaintext search index is persisted.
- The frontend store starts empty, is populated from typed IPC after unlock and is cleared on lock.
- Errors do not include credential contents or keys.

## Migration and recovery notes

- Schema v1 is upgraded to v2 by adding record type and wrapped-DEK columns.
- Legacy rows that do not have a wrapped DEK are not silently treated as v2 records. They are rejected by the payload-version/DEK checks.
- PRAGMA quick_check(1) and required-column validation run during repository initialization and reads.
- WAL and the main SQLite file are local application data. Cloud synchronization must use encrypted, consistent snapshots rather than live database/WAL copying.
- SQLite secure-delete does not guarantee forensic erasure from every filesystem, SSD or previous WAL page. Encryption at rest protects the data content; backups and snapshots require their own encrypted lifecycle.
