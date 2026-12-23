# Session and Clipboard Protection

## Persistent settings

SQLite schema version 3 adds a singleton security-settings row:

- automatic lock: 1–120 minutes, default 5;
- lock when the application window is minimized: enabled by default;
- clipboard auto-clear: 5–600 seconds, default 30.

Settings are validated in Rust before persistence and again when loaded. They contain policy values only, never credential content.

## Automatic lock

The Rust VaultManager records a monotonic Instant when the vault is created, unlocked or used. Every successful secret operation refreshes the timestamp. The backend monitor checks the deadline every 500 ms, independently of the WebView JavaScript timer.

A lock transition uses the exclusive operation gate. It waits for active credential operations, prevents new operations from starting, clears the in-memory Master Key and resets the activity timestamp. An activity heartbeat that arrives after the deadline cannot revive the expired session.

The frontend also schedules the deadline and registers user activity. This keeps the UI on the access screen promptly, while the Rust monitor remains the security boundary if the WebView is throttled or its timer is suspended. The Rust monitor, activity heartbeat and idle-lock command all clean up the clipboard lease and the generator's temporary password cache when they detect an expired session.

When the user enables lock-on-minimize, the frontend checks the Tauri window's minimized state after focus is lost. A normal focus change to another application does not itself count as minimizing.

## Windows clipboard ownership guard

For Windows, the native clipboard provider:

1. obtains the native HWND of the Vaultix window;
2. opens the clipboard with that HWND, allocates a movable UTF-16 block, and writes CF_UNICODETEXT;
3. stores GetClipboardSequenceNumber() and the owner HWND as a lease;
4. waits for the configured interval on a dedicated thread;
5. reopens the clipboard and checks the sequence number while holding the clipboard lock;
6. zeroes the text block before calling EmptyClipboard, but only when the sequence still matches the lease.

Copying a new value replaces the current lease. An older timer therefore cannot clear a newer Vaultix copy. If the user or another application changes the clipboard, the sequence number changes and Vaultix leaves that new content untouched. Manual lock, backend idle lock, window close and normal application exit use the same lease check.

The separate generator-copy IPC command accepts only the latest value registered by Rust's password generator. It is not an unrestricted text-to-clipboard bypass while the Vault is locked.

## Other platforms

The current non-Windows path uses the browser clipboard API and compares the current text with the copied text before attempting to clear it. This fallback is not an atomic ownership guarantee: a browser or operating-system permission failure leaves the clipboard unchanged, and the UI identifies this path as weaker than the Windows sequence guard.

This fallback is frontend-owned. If a non-Windows WebView is fully suspended, the Rust idle monitor cannot trigger the browser clipboard timer; native macOS and Linux clipboard providers are required for an equivalent independent cleanup guarantee.

## Limitations

Clipboard protection reduces accidental exposure; it cannot prevent another process, clipboard manager, remote desktop component or malware from reading copied text before it is cleared. The system clipboard can also retain historical copies outside Vaultix's control. Forced process termination bypasses graceful exit cleanup, so the configured timer is still important.
