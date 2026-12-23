::: {align="center"}
# 🔐 Vaultix

### Your passwords. Your privacy. Your vault.

**An offline-first password manager. Windows 11 x64 is the first target; Android, Linux, macOS and iOS are planned.**

[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Android-2563EB?style=for-the-badge)](#-platform-support)
[![Rust](https://img.shields.io/badge/backend-Rust-orange?style=for-the-badge&logo=rust)](#-technology-stack)
[![Tauri](https://img.shields.io/badge/desktop%20%26%20mobile-Tauri%202-24C8DB?style=for-the-badge&logo=tauri)](#-technology-stack)
[![Svelte](https://img.shields.io/badge/frontend-Svelte%205-FF3E00?style=for-the-badge&logo=svelte)](#-technology-stack)
[![TypeScript](https://img.shields.io/badge/language-TypeScript-3178C6?style=for-the-badge&logo=typescript)](#-technology-stack)

> 🚧 **Early development:** Vaultix is under active development.
> Security features and platform support are being implemented
> incrementally. Do not use it to store real credentials until the
> security implementation has been completed and independently reviewed.
:::

------------------------------------------------------------------------

## 📸 Screenshots

Application screenshots will be published in
[`docs/screenshots/`](docs/screenshots/).

  ---------------------------------------------------------------------------------
            Desktop --- Windows 11                     Mobile --- Android
  ------------------------------------------ --------------------------------------
           *Screenshot coming soon*                 *Screenshot coming soon*

   `docs/screenshots/windows-dashboard.png`   `docs/screenshots/android-vault.png`
  ---------------------------------------------------------------------------------

To add screenshots, place the image files in `docs/screenshots/` and
update the image references in this section.

------------------------------------------------------------------------

## ✨ Vision & Features

Vaultix is a **local-only, offline-first password manager**. The vault is
stored on the user's device. Cloud accounts, server-side storage and
automatic network synchronization are intentionally out of scope. Moving a
vault between installations is an explicit user-controlled encrypted
backup/import operation.

Implemented foundations:

- 🔐 Encrypted local SQLite vault with versioned migrations.
- 🗝️ Master-password unlock, Argon2id and envelope encryption.
- 🎲 Password generation and strength estimation.
- 🗂️ Credential records, categories, tags, search and favorites.
- 🔒 Automatic locking and protected clipboard operations.
- 🪟 Windows system tray, Quick Access and global hotkeys.
- 💾 Password-protected `.vxb` backup and restore (under CI hardening).

Planned capabilities include typed Secure Notes, Bank Cards and Personal
Identity records, a browser extension through a local-only authenticated
bridge, password-health analysis and recovery workflows.

## 📱 Platform Support

| Platform | Target | Status |
|---|---|---|
| Windows | Windows 11 x64 | Primary target; desktop features exist, installer validation remains |
| Android | Android devices | Initial platform scaffold; mobile build pipeline is not ready |
| Linux | x64 desktop | Planned |
| macOS | Apple Silicon and Intel | Planned |
| iOS | iPhone and iPad | Planned |

All platforms are intended to use the same versioned encrypted vault format.
Platform-specific secure storage, biometric APIs, clipboard and autofill
integration will remain behind platform adapters.

**No cloud synchronization is planned.** Encrypted backup/import/export is
the explicit way to transfer vault data between devices.

## 🛠️ Technology Stack

| Area | Technology | Status |
|---|---|---|
| Backend | Rust (Edition 2024) | Implemented |
| Application framework | Tauri 2 | Implemented |
| Frontend | Svelte 5 / SvelteKit | Implemented |
| Frontend language | TypeScript | Implemented |
| UI | CSS / adaptive layout | Implemented |
| Database | SQLite, schema v5 | Implemented |
| Key derivation | Argon2id | Implemented |
| Authenticated encryption | XChaCha20-Poly1305 | Implemented |
| Key hierarchy | Envelope encryption, per-record DEKs | Implemented |
| Secret memory handling | `zeroize`, short-lived backend sessions | Implemented |
| Primary desktop | Windows 11 x64 | Primary target |
| Additional platforms | Android, Linux, macOS, iOS | Roadmap |

## 🏗️ Architecture

Vaultix follows a modular **Frontend / Backend** architecture.

``` text
┌──────────────────────────────────────────────┐
│              Frontend — Svelte 5             │
│  UI · Features · State · Typed IPC Services  │
└──────────────────────┬───────────────────────┘
                       │ Tauri IPC
┌──────────────────────▼───────────────────────┐
│                 Backend — Rust               │
│ Commands · Services · DTOs · Validation      │
├──────────────────────────────────────────────┤
│ Security Engine │ Vault Engine │ Storage      │
│ Key Management  │ Repositories │ Migrations   │
├──────────────────────────────────────────────┤
│       Platform Abstraction / Adapters        │
│       Windows              Android           │
└──────────────────────────────────────────────┘
```

### 🖥️ Frontend

-   Feature-oriented Svelte 5 architecture.
-   Svelte Runes for reactive state (`$state`, `$derived`, `$effect`).
-   Strict TypeScript contracts.
-   Typed Tauri IPC services.
-   Reusable and accessible UI components.
-   Shared application logic with adaptive desktop/mobile layouts.

### ⚙️ Backend

-   Modular Rust crates/modules and clear ownership boundaries.
-   Thin Tauri command layer.
-   Service layer for application use cases.
-   Repository pattern for persistence.
-   Dedicated cryptography and key-management modules.
-   Platform adapters for operating-system integrations.
-   Structured errors and testable business logic.

### 🛡️ Security Boundaries

- The frontend never receives vault encryption keys.
- The master password is never persisted in plaintext.
- Credential payloads are encrypted before SQLite persistence.
- Per-record DEKs are wrapped by the vault master key.
- IPC commands validate incoming data; secret values are cleared where practical.
- SQLite stores ciphertext and technical metadata rather than credential fields.
- Backup snapshots are encrypted and held in memory; Restore validates the
  snapshot before replacing the active database.
- Platform-specific security features remain behind backend adapters.

The cryptographic implementation exists, but it has **not** been
independently audited. Do not use Vaultix as the only repository for critical
credentials until security review and release-hardening milestones are complete.

## 🚀 Getting Started

### Prerequisites --- Windows

Install or configure:

-   Windows 11 x64.
-   Rust stable with the `x86_64-pc-windows-msvc` target.
-   Node.js and npm.
-   Microsoft C++ Build Tools (MSVC).
-   WebView2 Runtime.

### Run locally

``` bash
git clone https://github.com/LolaKola/Vaultix.git
cd Vaultix

npm install
npm run tauri:dev
```

### Build

``` bash
npm run check
npm run build
npm run tauri:build
```

Build artifacts are generated under `src-tauri/target/release/bundle/`.

### 🤖 Android development

Android is a planned target, not yet a ready-to-build release. The repository
contains an initial platform module, but the generated Tauri Android project
and complete mobile build/test pipeline still need to be added.

## 🧰 Development Commands

  Command                       Description
  ----------------------------- ---------------------------------------
  `npm run dev`                 Start the Vite development server
  `npm run build`               Build the frontend
  `npm run preview`             Preview the production frontend
  `npm run tauri:dev`           Run the desktop application
  `npm run tauri:build`         Build the desktop application
  `npm run tauri:info`          Display Tauri environment information
  `npm run check`               Check Svelte and TypeScript
  `npm run format:rust`         Format Rust code
  `npm run format:rust:check`   Verify Rust formatting
  `npm run check:rust`          Run `cargo check`
  `npm run test:rust`           Run Rust tests
  `npm run check:all`           Run the configured project checks

## 🧪 Manual Verification

- [Windows manual checklist](docs/testing/windows-manual-checklist.md)
- [Encrypted backup documentation](docs/features/backups.md)
- [Encrypted storage layout](docs/security/storage-layout.md)

## 🤖 CI --- Continuous Integration

The active GitHub Actions workflow is [`.github/workflows/ci.yml`](.github/workflows/ci.yml).
It runs on Windows for pushes and pull requests to `main` and checks:

- `npm ci`, Svelte/TypeScript validation and the frontend production build.
- Rust formatting with `cargo fmt --check`.
- Backend compilation with `cargo check`.
- Rust tests with `cargo test`.

See the [GitHub Actions runs](https://github.com/LolaKola/Vaultix/actions)
for the latest execution status.

## 🗺️ Roadmap

The roadmap is reconciled with the current `main` branch. Implemented
foundations are checked off; incomplete or unverified work remains open.

- [x] Project foundation, Svelte 5 frontend and modular Rust/Tauri backend.
- [x] Typed IPC contracts and SQLite schema/migrations.
- [x] Argon2id, XChaCha20-Poly1305, envelope encryption and secure-memory handling.
- [x] Master-password lifecycle, credential CRUD, categories, tags, search and favorites.
- [x] Password generator, clipboard protection, auto-lock and Windows Quick Access.
- [ ] Backup & Restore CI hardening and manual recovery verification.
- [ ] Secure Notes, Bank Cards and Personal Identity workflows.
- [ ] Browser Extension with a local-only desktop bridge.
- [ ] Password Health, duplicate detection and expiration reminders.
- [ ] Smart Collections, Trash & Recovery and extended import/export.
- [ ] Scheduled backups, Security Audit Log and screenshot protection.
- [ ] Emergency Access and Personal / Family / Team / Enterprise workspaces.
- [ ] Android, Linux, macOS and iOS delivery; Windows release validation.
- [ ] Signed auto-updates, independent security review and production release.

See [`docs/ROADMAP.md`](docs/ROADMAP.md) for detailed phases and acceptance criteria.

## 📁 Repository Layout

The project will evolve toward the following structure:

``` text
Vaultix/
├── .github/
│   └── workflows/
│       └── ci.yml
├── docs/
│   ├── screenshots/
│   │   ├── windows-dashboard.png
│   │   └── android-vault.png
│   └── architecture/
├── src/
│   └── lib/
│       ├── components/
│       ├── features/
│       ├── services/
│       ├── stores/
│       └── types/
├── src-tauri/
│   └── src/
│       ├── commands/
│       ├── core/
│       ├── platform/
│       ├── security/
│       ├── services/
│       ├── storage/
│       └── vault/
├── package.json
└── README.md
```

Directories and files will be added as their corresponding architecture
stages are implemented.

## 🔒 Security Reporting

Please do not publish exploitable vulnerability details in public
issues.

A private security reporting process will be documented before the first
production release. Until then, do not submit real passwords, private
keys, recovery codes or other secrets in issues or discussions.

## 📜 License

This project is licensed under the MIT License. See [`LICENSE`](LICENSE)
when the license file is added.

------------------------------------------------------------------------

::: {align="center"}
**🔐 Vaultix --- Privacy by design. Security by default.**

*Built with Rust 🦀, Tauri ⚡ and Svelte ❤️*
:::
