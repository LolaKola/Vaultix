# Windows System Tray and Quick Access

## System tray

The Desktop application registers a native Tauri tray icon during setup. The icon is generated from an in-memory RGBA image while the project does not yet contain a user-provided application icon.

The tray menu provides:

- Open Vaultix (Ctrl+Alt+O): restores and focuses the main window.
- Quick Access (Ctrl+Alt+Space): opens or hides the compact password utility.
- Lock Vault (Ctrl+Alt+L): clears the Vault session, clipboard lease and the cached generator result.
- Exit: locks the Vault, clears temporary secrets and exits the process.

The global shortcuts are registered with the Windows RegisterHotKey API on a dedicated message thread. If another process has already registered a combination, Vaultix keeps running and the corresponding tray menu command remains available. The thread unregisters successfully registered combinations during normal shutdown.

Closing the main window hides it into the tray and locks the Vault. Closing Quick Access only hides that compact window. The tray handle is retained in Tauri application state for the full process lifetime.

## Quick Access

Quick Access is a separate Tauri WebviewWindow that loads the same built index.html as the main window. The Svelte route checks the native window label and renders the compact component for the quick-access window.

The compact window supports:

- Unlocking the Vault with the master password.
- Browsing decrypted credential metadata while the Vault is unlocked through a dedicated summary IPC DTO that excludes passwords and notes; search covers title, username, website, category and record type.
- Filtering the list to favorites and ordering records by most recently updated.
- Copying a saved credential password through the configured clipboard protection service without revealing it in the list.
- Refreshing the list when either window creates or changes a credential.
- Generating a 24-character password with the Rust password generator.
- Copying a generated password with the configured clipboard timeout.
- Saving a generated password as a new encrypted login record.
- Locking the Vault and returning to the main window.

The compact list is cleared on lock events, and stale asynchronous list responses are discarded. Search and favorite filtering are performed locally against the decrypted in-memory list; synchronization events contain no secret values.

Saving requires an unlocked Vault. Generating and copying a new password are available while locked.

The generated-password copy command is not a generic clipboard-write command. Rust records the latest generator output in a Zeroizing<String> cache; the copy request must exactly match that issued value. A new generated password replaces the previous authorization. Lock, idle expiry and application exit clear the cache.

The two windows synchronize lock state and credential changes through app-scoped Tauri events. Secret contents are not included in the synchronization events.

## Remaining desktop quick-access work

The current shortcuts are fixed defaults and are not yet user-configurable. Windows Widgets integration (Win+W) remains a separate milestone. A tray popup is not a Windows Widget and does not register a Widgets surface.
