::: {align="center"}
# 🔐 Vaultix

### Your passwords. Your privacy. Your vault.

**A modern, local-first password manager for Windows and Android.**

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

Vaultix aims to be a secure, convenient password manager with a
local-first approach.

-   🔐 **Encrypted vault** --- protect stored credentials with modern
    authenticated encryption.
-   🗝️ **Master Password** --- derive vault-unlock keys without storing
    the master password.
-   🎲 **Password generator** --- create strong, configurable passwords.
-   🗂️ **Organization** --- organize credentials with categories, tags
    and search.
-   🔒 **Automatic locking** --- lock the vault after a configurable
    period of inactivity.
-   📋 **Clipboard protection** --- optionally clear copied secrets
    after a timeout.
-   🔑 **Two-factor authentication** --- TOTP support planned.
-   💾 **Encrypted backups** --- password-protected .vxb export and
    restore with authenticated encryption.
-   🪟 **Windows integration** --- Windows Hello support planned.
-   📱 **Android support** --- a mobile experience built on the shared
    Rust and Svelte foundation.

> Feature descriptions above represent project goals. A feature is not
> considered implemented until it is available, tested and documented.

## 📱 Platform Support

  Platform          Target            Status
  ----------------- ----------------- -------------------------
  Windows           Windows 11 x64    🛠️ Initial development
  Android           Android devices   🗺️ Planned
  Other platforms   To be evaluated   💡 Future consideration

Vaultix is being designed with cross-platform boundaries from the
beginning. Platform-specific functionality (such as Windows Hello,
Android biometrics, secure storage and clipboard handling) will live
behind platform-specific Rust interfaces rather than being embedded in
shared business logic.

## 🛠️ Technology Stack

  Area                       Technology
  -------------------------- --------------------------------
  Backend                    Rust
  Application framework      Tauri 2
  Frontend                   Svelte 5
  Frontend language          TypeScript
  UI                         CSS / platform-adaptive design
  Desktop target             Windows 11 x64
  Mobile target              Android
  Database                   SQLite (versioned schema/bootstrap implemented)
  Key derivation             Argon2id --- planned
  Authenticated encryption   XChaCha20-Poly1305 --- planned

Cryptographic algorithms and parameters will be finalized as part of the
security design and reviewed before production use.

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

-   The frontend must never receive vault encryption keys.
-   The master password must never be persisted in plaintext.
-   Sensitive data must be encrypted before being written to persistent
    storage.
-   IPC commands must validate all incoming data.
-   Tauri capabilities and permissions must follow least privilege.
-   Secrets should remain in memory for the shortest practical time.
-   Backups must be encrypted and integrity-protected.
-   Platform-specific secure-storage features must be isolated behind
    backend interfaces.

The current SQLite stage creates and validates the schema only. It does
not yet create a vault or accept credential data. Entry and category
payloads are reserved for authenticated ciphertext; encryption is a
separate upcoming milestone.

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

Android support is planned. Android builds require the Android
development toolchain, including Android Studio, Android SDK, Android
NDK and the Rust Android target. The exact setup instructions will be
added when the Android build pipeline is introduced.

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

## 🧪 Windows Manual Verification

Before testing desktop features, follow the [Windows manual checklist](docs/testing/windows-manual-checklist.md). The actual SQLite location and encrypted storage layout are documented in [Storage Layout](docs/security/storage-layout.md).

## 🤖 CI --- Continuous Integration

GitHub Actions will be used to automate project validation on pushes and
pull requests.

The initial CI pipeline should cover:

-   📦 Install the locked npm dependencies with `npm ci`.
-   🧩 Synchronize SvelteKit and run Svelte/TypeScript checks.
-   🏗️ Build the frontend.
-   🦀 Check Rust formatting with `cargo fmt --check`.
-   🔍 Compile-check the Rust backend with `cargo check`.
-   🧪 Run Rust tests with `cargo test`.
-   🔐 Keep dependency and build configuration reproducible.

Planned workflow location:

``` text
.github/
└── workflows/
    └── ci.yml
```

> ℹ️ The workflow is a planned project task. The CI badge and automated
> status should be enabled after `.github/workflows/ci.yml` has been
> added and its first run has completed successfully.

## 🗺️ Roadmap

-   [ ] 🧱 Project foundation and repository setup
-   [ ] 🧭 Frontend architecture
-   [ ] ⚙️ Modular Rust backend architecture
-   [ ] 🔌 Typed and validated IPC contracts
-   [x] 🗄️ SQLite storage bootstrap and versioned schema
-   [ ] 🔐 Cryptographic engine and key hierarchy
-   [ ] 🔒 Encrypted vault storage
-   [ ] 🔑 Master Password authentication and vault lifecycle
-   [ ] 🗂️ Credential management, categories and search
-   [ ] 🎲 Password generator and strength analysis
-   [ ] 📋 Clipboard protection and automatic locking
-   [x] 💾 Encrypted backup and restore
-   [ ] 🪟 Windows integration and Windows Hello
-   [ ] 📱 Android application and platform integrations
-   [ ] 🤖 GitHub Actions CI
-   [ ] 🧪 Security tests, threat modelling and independent review
-   [ ] 📦 Release packaging and distribution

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
