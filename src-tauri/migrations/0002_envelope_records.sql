-- Версия 2: отдельный DEK и тип записи для envelope encryption.
-- Legacy-строки получают пустой wrapped_dek и не выдаются как валидные записи:
-- приложение никогда не пытается трактовать старый формат как новый.

ALTER TABLE entries
    ADD COLUMN record_type TEXT NOT NULL DEFAULT 'login';

ALTER TABLE entries
    ADD COLUMN wrapped_dek BLOB NOT NULL DEFAULT X'';

CREATE INDEX idx_entries_record_type
    ON entries (record_type);

CREATE INDEX idx_entries_updated_at_id
    ON entries (updated_at DESC, id ASC);
