# Vaultix — Product & Engineering Roadmap

**Updated:** 2026-12-23  
**Audited branch:** `main`  
**Audited baseline:** `512ea83dac783a569f5865663890142a38c863b3`

## Product decisions

- **Storage:** local-only and offline-first. No cloud vault, server-side database or automatic network synchronization.
- **Primary platform:** Windows 11 x64.
- **Additional platforms:** Android, Linux, macOS and iOS.
- **Editions:** Personal, Family Vault, Team Vault and Enterprise.
- **Data transfer:** explicit user-controlled encrypted backup and import/export.
- **Browser integration:** extension communicates with the unlocked desktop app through a narrowly scoped local authenticated bridge.

Family, Team and Enterprise editions must respect the local-only decision. Their first implementation will use local profiles, local workspaces, role and policy templates, and user-mediated encrypted transfer. Remote collaboration, remote administration and real-time cross-device sharing are out of scope unless the storage decision is explicitly changed.

## Status legend

- ✅ Implemented in the current repository.
- 🟡 Partially implemented or awaiting successful verification.
- ⬜ Not implemented.
- Security-sensitive features are not production-ready merely because they compile; they also require negative tests, threat modelling and independent review.

## Current implementation baseline

### Completed foundations

- ✅ Rust + Tauri 2 backend with modular commands, services, storage, security and vault modules.
- ✅ Svelte 5 / SvelteKit frontend using runes and typed TypeScript IPC contracts.
- ✅ Local SQLite storage with versioned migrations through schema v5.
- ✅ Argon2id key derivation and XChaCha20-Poly1305 authenticated encryption.
- ✅ Envelope encryption with independent per-record DEKs and authenticated record metadata.
- ✅ Master-password create/unlock/lock lifecycle, backend session key handling and idle auto-lock.
- ✅ Encrypted credential CRUD, categories, tags, search and favorites.
- ✅ Password generator and strength analysis.
- ✅ Windows clipboard ownership checks, timed clipboard clearing, system tray, Quick Access and global hotkeys.
- ✅ Settings persistence and password-protected `.vxb` backup/restore implementation.

### Partially complete / awaiting verification

- 🟡 **Backup & Restore:** UI and encrypted backup implementation exist. The current CI has not passed the restore test: SQLite returned `SQLITE_CANTOPEN` during deserialization of a WAL-mode snapshot. A later CI run also detected formatting differences in `restore_backup()`; the current `main` has that formatting adjusted, but the end-to-end test still needs a green run.
- 🟡 **Windows delivery:** Windows integrations exist and MSI/NSIS packaging is configured; installer install/upgrade/uninstall behavior needs manual verification.
- 🟡 **Android:** an initial platform module exists, but `src-tauri/gen/android` and a complete mobile build/test pipeline are missing.
- 🟡 **CI:** active workflow checks frontend, formatting, compile and tests; it must be green after P0.
- 🟡 **Security assurance:** unit tests exist, but independent crypto review, complete threat modelling, crash-recovery tests and fuzzing remain outstanding.

## P0 — Backup & Restore reliability

**Status:** 🟡 In progress  
**Goal:** make recovery safe and repeatable before adding more secret-bearing record types.

Deliverables:
- Normalize SQLite file-format header bytes 18 and 19 in a zeroizing in-memory copy before `sqlite3_deserialize()`.
- Preserve compatibility with existing encrypted `.vxb` files created from WAL-mode databases.
- Reject malformed headers, truncated files, unsupported versions, incorrect passwords and modified ciphertext.
- Validate SQLite schema, integrity checks, vault metadata and security settings before replacing the active database.
- Verify failed Restore leaves the current vault unchanged.
- Verify successful Restore destroys the old session key and leaves the restored vault locked.
- Pass the complete Windows CI suite and the manual backup checklist.

Acceptance criteria:
- All Rust tests pass on Windows CI.
- Backup restores into a fresh installation.
- Wrong password, tampered file, truncated file and invalid SQLite header do not modify the active database.
- The restored vault unlocks with its original master password, not the backup password.
- No plaintext SQLite snapshot is written to a temporary file.

## P1 — Typed secret records

**Status:** ⬜ Planned  
**Goal:** implement complete workflows behind record types already listed in the UI.

Deliverables:
- **Secure Notes:** protected body, title, category, tags and safe rendering; attachments may follow separately.
- **Bank Cards:** cardholder, PAN, expiry, security code, issuer and billing data. Sensitive values stay inside encrypted payloads and never appear in list summaries.
- **Personal Identity:** document type/number, country, names, dates and address with type-specific validation.
- Dedicated create/edit/detail views and record-type-aware list summaries.
- Rust-side allowlists, length limits and validation for every added field.
- Backward-compatible serde defaults for old encrypted records.
- Tests proving data survives lock/reopen and encrypted backup/restore while remaining absent from summaries, logs and error output.

Acceptance criteria:
- Existing login records remain readable without data loss.
- New record types roundtrip through storage and backup/restore.
- Search and favorites work without plaintext SQLite indexes.

## P2 — Browser Extension and local bridge

**Status:** ⬜ Planned

Deliverables:
- Chromium-based browsers and Firefox first; Safari integration follows macOS readiness.
- Native Messaging host on Windows, Linux and macOS.
- Narrowly scoped local transport and platform bridge where Native Messaging is unavailable.
- Explicit extension pairing and per-origin permissions.
- Require an unlocked vault; never keep the master key or persistent vault secrets in the extension.
- Origin validation, replay protection, request limits, rate limiting and lock-state events.
- User-confirmed fill, save and update flows.

Acceptance criteria:
- The extension cannot read credentials while Vault is locked.
- A website cannot request credentials for a different origin.
- No credentials, vault contents or pairing secrets are sent to remote services or telemetry.

## P3 — Password Health Dashboard

**Status:** ⬜ Planned

Deliverables:
- Weak-password analysis using the local strength service.
- Duplicate/reused-password detection in memory after unlock.
- Expiration dates and user-configurable reminders.
- Dashboard counts and record references, not raw password values.
- Local recalculation without plaintext password indexes.

Acceptance criteria:
- Analysis never runs against a locked vault.
- No plaintext secret is persisted for analytics.
- Duplicate detection does not expose password values in lists, logs or notifications.

## P4 — Smart Collections, Trash and portability

**Status:** ⬜ Planned  
**Existing foundation:** favorites, categories, tags and search are implemented.

Deliverables:
- Smart Collections from saved local filters and rules.
- Trash with encrypted soft-delete metadata, restore and explicit permanent purge.
- Import from Bitwarden, 1Password and KeePass using local file selection.
- Export to encrypted Vaultix backup and guarded interoperable formats.
- Import preview, duplicate handling, schema validation and rollback-safe transactions.
- Preserve tags, categories, favorites and record-type fields where source formats support them.

Acceptance criteria:
- Failed imports are atomic.
- Trash contents remain encrypted at rest.
- Plaintext exports require an explicit warning and confirmation.
- Import parsers have size limits and malformed-input tests.

## P5 — Scheduled backups, audit and interface privacy

**Status:** ⬜ Planned

Deliverables:
- Scheduled local backups with retention, rotation and integrity checks.
- Backup passwords must not be stored in plaintext settings; use OS credential protection or user authorization.
- Security Audit Log for unlock, lock, restore, export, import, delete and security-setting changes.
- Audit entries must never contain password, card, identity or recovery secret values.
- Screenshot protection through platform adapters and sensitive-content masking.
- Crash-safe recovery for interrupted backup/restore and atomic local file replacement.

Acceptance criteria:
- Backup scheduling is local and configurable.
- Audit logs contain no credential secret material.
- UI reports when the OS cannot guarantee screenshot prevention; masking is the fallback.

## P6 — Emergency Access

**Status:** ⬜ Planned

Deliverables:
- User-configured trusted emergency recipient.
- Recipient-specific encrypted recovery package with explicit owner consent.
- Local approval/delay workflow, expiry, revocation and audit event.
- Clear recovery instructions and tested revocation/failure paths.

Local-only constraint:
- Initial Emergency Access uses a user-mediated encrypted package and local approval. Automatic remote timed release is out of scope because it requires network services.

Acceptance criteria:
- Emergency package cannot decrypt the vault without required recovery material.
- Owner can revoke an unused grant.
- Recovery does not weaken the normal master-password path.

## P7 — Personal, Family, Team and Enterprise editions

**Status:** ⬜ Planned

Deliverables:
- **Personal:** one local user vault and personal security settings.
- **Family Vault:** multiple local profiles, local shared collections and explicit encrypted handoff.
- **Team Vault:** local workspace, role templates and policies for a managed workstation.
- **Enterprise:** offline policy configuration, audit export, deployment controls and administrator-managed local profiles.
- Data separation between profiles/workspaces and independent encryption boundaries.

Constraint:
- Remote collaboration, cloud-hosted shared vaults and automatic cross-device synchronization are not included.

## P8 — Cross-platform delivery

**Status:** 🟡 Shared architecture exists; platform delivery remains incomplete.

| Platform | Current state | Remaining work |
|---|---|---|
| Windows 11 x64 | Primary target; Windows integrations exist | Installer QA, OS credential integration, updater and manual test matrix |
| Android | Initial Rust scaffold | Tauri Android project, biometrics, secure-window, autofill and APK/AAB pipeline |
| Linux | Planned | Desktop adapters, Secret Service/KWallet, clipboard and packages |
| macOS | Planned | Keychain, signing/notarization, native messaging and Safari extension |
| iOS | Planned | iOS project, Keychain/Secure Enclave, AutoFill extension and App Store pipeline |

All platforms use the same versioned encrypted vault format. Platform-specific security stays behind Rust interfaces.

## P9 — Updates, security testing and production release

**Status:** 🟡 CI foundation exists; release hardening remains.

Deliverables:
- Signed automatic updates with signature verification and rollback-safe installation.
- Windows MSI/NSIS, Android APK/AAB, Linux packages, macOS app/DMG and iOS distribution.
- Automated migration, backup/restore, tamper, concurrency, import and crash-recovery tests.
- Fuzzing for backup headers, IPC payloads, import parsers and serialized records.
- Threat model, dependency review, vulnerability reporting and independent security audit.
- Reproducible release checks and tested install/upgrade/uninstall procedures.

Acceptance criteria:
- All supported platform pipelines are green.
- Installer and update signatures are verified.
- No unresolved critical/high security findings remain.
- Backup/restore and upgrade behavior have documented test evidence.

## Explicitly out of scope

- Cloud synchronization and server-side vault storage.
- Remote team collaboration and automatic multi-device sharing.
- Telemetry containing vault metadata or secret material.
- Browser-extension storage of master keys or long-lived plaintext credentials.
