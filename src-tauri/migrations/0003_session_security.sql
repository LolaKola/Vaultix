-- Версия 3: постоянные настройки блокировки и очистки буфера.
-- Ограничения дублируются в Rust до записи, чтобы повреждённая БД не могла отключить защиту.

CREATE TABLE security_settings (
    singleton_id INTEGER PRIMARY KEY CHECK (singleton_id = 1),
    auto_lock_minutes INTEGER NOT NULL CHECK (auto_lock_minutes BETWEEN 1 AND 120),
    lock_on_minimize INTEGER NOT NULL CHECK (lock_on_minimize IN (0, 1)),
    clipboard_clear_seconds INTEGER NOT NULL CHECK (clipboard_clear_seconds BETWEEN 5 AND 600),
    updated_at INTEGER NOT NULL
);

INSERT INTO security_settings (
    singleton_id,
    auto_lock_minutes,
    lock_on_minimize,
    clipboard_clear_seconds,
    updated_at
)
VALUES (1, 5, 1, 30, CAST(strftime('%s', 'now') AS INTEGER));
