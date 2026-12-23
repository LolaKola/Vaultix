# Windows System Tray and Quick Access

## System tray

The Desktop application registers a native Tauri tray icon during setup. The icon is generated from an in-memory RGBA image while the project does not yet contain a user-provided application icon.

The tray menu provides:

- Open Vaultix: restores and focuses the main window.
- Quick Access: opens the compact password utility.
- Lock Vault: clears the Vault session, clipboard lease and the cached generator result.
- Exit: locks the Vault, clears temporary secrets and exits the process.

Closing the main window hides it into the tray and locks the Vault. Closing Quick Access only hides that compact window. The tray handle is retained in Tauri application state for the full process lifetime.

## Quick Access

Quick Access is a separate Tauri WebviewWindow that loads the same built index.html as the main window. The Svelte route checks the native window label and renders the compact component for the quick-access window.

The compact window supports:

- Unlocking the Vault with the master password.
- Generating a 24-character password with the Rust password generator.
- Copying a generated password with the configured clipboard timeout.
- Saving a generated password as a new encrypted login record.
- Locking the Vault and returning to the main window.

Saving requires an unlocked Vault. Generating and copying a new password are available while locked.

The generated-password copy command is not a generic clipboard-write command. Rust records the latest generator output in a Zeroizing<String> cache; the copy request must exactly match that issued value. A new generated password replaces the previous authorization. Lock, idle expiry and application exit clear the cache.

The two windows synchronize lock state and credential changes through app-scoped Tauri events. Secret contents are not included in the synchronization events.

## Remaining desktop quick-access work

Global keyboard shortcuts and Windows Widgets integration (Win+W) are separate milestones. A tray popup is not a Windows Widget and does not register a Widgets surface.
