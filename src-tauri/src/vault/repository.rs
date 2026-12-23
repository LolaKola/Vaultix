use std::{io::Cursor, path::PathBuf, time::Duration};

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{
    Connection, MAIN_DB, OpenFlags, OptionalExtension, TransactionBehavior, backup::Backup, params,
};
use zeroize::Zeroizing;

use crate::storage::backup::MAX_BACKUP_DATABASE_SIZE;

use super::{
    models::{
        EncryptedBrowserSite, EncryptedCategory, EncryptedCredential, EncryptedTag,
        SecuritySettings, VaultMetadata,
        VaultStorageState,
    },
    validation::validate_schema,
};

const CURRENT_SCHEMA_VERSION: i64 = 6;

const INITIAL_MIGRATION: &str = include_str!("../../migrations/0001_initial.sql");
const ENVELOPE_MIGRATION: &str = include_str!("../../migrations/0002_envelope_records.sql");
const SESSION_SECURITY_MIGRATION: &str = include_str!("../../migrations/0003_session_security.sql");
const TAG_CATALOG_MIGRATION: &str = include_str!("../../migrations/0004_tag_catalog.sql");
const TAG_ID_COMPAT_MIGRATION: &str = include_str!("../../migrations/0005_tag_uuid_compat.sql");
const BROWSER_AUTOFILL_MIGRATION: &str =
    include_str!("../../migrations/0006_browser_autofill_sites.sql");

#[derive(Debug, Clone)]
pub(super) struct VaultRepository {
    database_path: PathBuf,
}

impl VaultRepository {
    /// Создаём каталог приложения, SQLite и применяем миграции.
    pub(super) fn initialize(app_data_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&app_data_dir)
            .context("Не удалось создать каталог данных Vaultix")?;

        let database_path = app_data_dir.join("vaultix.sqlite3");

        let mut connection =
            Connection::open(&database_path).context("Не удалось создать локальную базу SQLite")?;

        configure_connection(&connection)?;

        connection.pragma_update(None, "journal_mode", "WAL")?;

        apply_migrations(&mut connection)?;

        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        Ok(Self { database_path })
    }

    /// Открываем существующую БД без SQLITE_OPEN_CREATE.
    fn open_existing_connection(&self) -> Result<Connection> {
        let connection =
            Connection::open_with_flags(&self.database_path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .context("Не удалось открыть существующую базу SQLite")?;

        configure_connection(&connection)?;

        Ok(connection)
    }

    /// Создаём согласованный снимок базы через SQLite online backup API в памяти.
    pub(super) fn snapshot_database(&self) -> Result<Zeroizing<Vec<u8>>> {
        let source = self
            .open_existing_connection()
            .context("Не удалось открыть исходную БД для резервной копии")?;
        validate_schema(&source, CURRENT_SCHEMA_VERSION)
            .context("Исходная БД не прошла проверку перед резервным копированием")?;

        let mut snapshot =
            Connection::open_in_memory().context("Не удалось создать SQLite snapshot в памяти")?;
        {
            let backup = Backup::new(&source, &mut snapshot)
                .context("Не удалось начать SQLite online backup")?;
            backup
                .run_to_completion(128, Duration::from_millis(10), None)
                .context("Не удалось завершить SQLite online backup")?;
        }

        let serialized = snapshot
            .serialize(MAIN_DB)
            .context("Не удалось сериализовать SQLite snapshot")?;
        ensure!(
            !serialized.is_empty() && serialized.len() <= MAX_BACKUP_DATABASE_SIZE,
            "Размер базы превышает лимит резервной копии"
        );

        // Снимок очищается при выходе из области видимости после шифрования.
        Ok(Zeroizing::new(serialized.to_vec()))
    }

    /// Проверяем snapshot до любого изменения активной базы.
    pub(super) fn inspect_snapshot(&self, snapshot: &[u8]) -> Result<VaultMetadata> {
        let connection = deserialize_snapshot(snapshot)?;
        let metadata = connection
            .query_row(
                "
                SELECT
                    format_version,
                    kdf_salt,
                    kdf_parameters,
                    wrapped_master_key,
                    key_check,
                    created_at,
                    updated_at
                FROM vault_metadata
                WHERE singleton_id = 1
                ",
                [],
                |row| {
                    Ok(VaultMetadata {
                        format_version: row.get(0)?,
                        kdf_salt: row.get(1)?,
                        kdf_parameters: row.get(2)?,
                        wrapped_master_key: row.get(3)?,
                        key_check: row.get(4)?,
                        created_at: row.get(5)?,
                        updated_at: row.get(6)?,
                    })
                },
            )
            .optional()?
            .context("В резервной копии отсутствует заголовок Vault")?;

        // Проверяем настройки до замены действующей базы, чтобы ошибка в snapshot
        // не могла привести к частично завершённому Restore.
        let settings = connection.query_row(
            "
            SELECT auto_lock_minutes, lock_on_minimize, clipboard_clear_seconds
            FROM security_settings
            WHERE singleton_id = 1
            ",
            [],
            |row| {
                Ok(SecuritySettings {
                    auto_lock_minutes: row.get(0)?,
                    lock_on_minimize: row.get::<_, i64>(1)? != 0,
                    clipboard_clear_seconds: row.get(2)?,
                })
            },
        )?;
        validate_security_settings(&settings)?;

        Ok(metadata)
    }

    /// Переносим предварительно проверенный snapshot в активную БД без plaintext-файлов.
    pub(super) fn replace_database_from_snapshot(&self, snapshot: &[u8]) -> Result<()> {
        let source = deserialize_snapshot(snapshot)
            .context("Не удалось проверить SQLite snapshot перед восстановлением")?;
        let mut destination = self
            .open_existing_connection()
            .context("Не удалось открыть текущую БД для восстановления резервной копии")?;

        {
            let backup = Backup::new(&source, &mut destination)
                .context("Не удалось начать восстановление SQLite snapshot")?;
            backup
                .run_to_completion(128, Duration::from_millis(10), None)
                .context("Не удалось перенести SQLite snapshot в активную БД")?;
        }

        validate_schema(&destination, CURRENT_SCHEMA_VERSION)
            .context("Восстановленная БД не прошла проверку схемы")?;
        Ok(())
    }

    /// Получаем реальное состояние хранилища.
    pub(super) fn read_state(&self) -> Result<VaultStorageState> {
        let connection = self.open_existing_connection()?;

        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let vault_exists: i64 = connection.query_row(
            "SELECT EXISTS(
                SELECT 1
                FROM vault_metadata
                WHERE singleton_id = 1
            )",
            [],
            |row| row.get(0),
        )?;

        Ok(VaultStorageState {
            database_ready: true,
            vault_exists: vault_exists == 1,
        })
    }

    /// Загружаем криптографический заголовок существующего Vault.
    pub(super) fn read_metadata(&self) -> Result<Option<VaultMetadata>> {
        let connection = self.open_existing_connection()?;

        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let metadata = connection
            .query_row(
                "
                SELECT
                    format_version,
                    kdf_salt,
                    kdf_parameters,
                    wrapped_master_key,
                    key_check,
                    created_at,
                    updated_at
                FROM vault_metadata
                WHERE singleton_id = 1
                ",
                [],
                |row| {
                    Ok(VaultMetadata {
                        format_version: row.get(0)?,
                        kdf_salt: row.get(1)?,
                        kdf_parameters: row.get(2)?,
                        wrapped_master_key: row.get(3)?,
                        key_check: row.get(4)?,
                        created_at: row.get(5)?,
                        updated_at: row.get(6)?,
                    })
                },
            )
            .optional()?;

        Ok(metadata)
    }

    /// Сохраняем заголовок Vault одной транзакцией.
    /// Повторное создание Vault запрещено даже при конкурентном вызове.
    pub(super) fn insert_metadata(&self, metadata: &VaultMetadata) -> Result<()> {
        let mut connection = self.open_existing_connection()?;

        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let exists: i64 = transaction.query_row(
            "SELECT EXISTS(
                SELECT 1
                FROM vault_metadata
                WHERE singleton_id = 1
            )",
            [],
            |row| row.get(0),
        )?;

        ensure!(exists == 0, "Хранилище уже существует");

        transaction.execute(
            "
            INSERT INTO vault_metadata (
                singleton_id,
                format_version,
                kdf_salt,
                kdf_parameters,
                wrapped_master_key,
                key_check,
                created_at,
                updated_at
            )
            VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
            params![
                metadata.format_version,
                metadata.kdf_salt,
                metadata.kdf_parameters,
                metadata.wrapped_master_key,
                metadata.key_check,
                metadata.created_at,
                metadata.updated_at,
            ],
        )?;

        transaction.commit()?;

        Ok(())
    }

    /// Загружаем настройки безопасности из SQLite.
    pub(super) fn read_security_settings(&self) -> Result<SecuritySettings> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let settings = connection.query_row(
            "
            SELECT auto_lock_minutes, lock_on_minimize, clipboard_clear_seconds
            FROM security_settings
            WHERE singleton_id = 1
            ",
            [],
            |row| {
                Ok(SecuritySettings {
                    auto_lock_minutes: row.get(0)?,
                    lock_on_minimize: row.get::<_, i64>(1)? != 0,
                    clipboard_clear_seconds: row.get(2)?,
                })
            },
        )?;

        validate_security_settings(&settings)?;
        Ok(settings)
    }

    /// Сохраняем настройки одной транзакцией.
    pub(super) fn save_security_settings(&self, settings: &SecuritySettings) -> Result<()> {
        validate_security_settings(settings)?;

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let changed = transaction.execute(
            "
            UPDATE security_settings
            SET auto_lock_minutes = ?1,
                lock_on_minimize = ?2,
                clipboard_clear_seconds = ?3,
                updated_at = CAST(strftime('%s', 'now') AS INTEGER)
            WHERE singleton_id = 1
            ",
            params![
                settings.auto_lock_minutes,
                if settings.lock_on_minimize {
                    1_i64
                } else {
                    0_i64
                },
                settings.clipboard_clear_seconds
            ],
        )?;

        ensure!(changed == 1, "Настройки безопасности не найдены в SQLite");

        transaction.commit()?;
        Ok(())
    }

    /// Добавляем новую запись одной транзакцией.
    pub(super) fn insert_entry(&self, entry: &EncryptedCredential) -> Result<()> {
        ensure!(
            entry.payload_version == 2,
            "Неподдерживаемая версия содержимого записи"
        );
        ensure!(!entry.wrapped_dek.is_empty(), "Пустой wrapped DEK");
        ensure!(!entry.encrypted_payload.is_empty(), "Пустой ciphertext");

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        transaction.execute(
            "
            INSERT INTO entries (
                id, record_type, wrapped_dek, encrypted_payload,
                payload_version, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
            params![
                entry.id,
                entry.record_type,
                entry.wrapped_dek,
                entry.encrypted_payload,
                entry.payload_version,
                entry.created_at,
                entry.updated_at,
            ],
        )?;

        transaction.commit()?;
        Ok(())
    }

    /// Возвращаем одну зашифрованную запись без расшифрования на уровне SQLite.
    pub(super) fn get_entry(&self, id: &str) -> Result<Option<EncryptedCredential>> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let entry = connection
            .query_row(
                "
                SELECT id, record_type, wrapped_dek, encrypted_payload,
                       payload_version, created_at, updated_at
                FROM entries
                WHERE id = ?1
                ",
                [id],
                map_encrypted_credential,
            )
            .optional()?;

        Ok(entry)
    }

    /// Возвращаем зашифрованные строки; фильтрация по секретным полям выполняется только после расшифрования.
    pub(super) fn list_entries(&self) -> Result<Vec<EncryptedCredential>> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let mut statement = connection.prepare(
            "
            SELECT id, record_type, wrapped_dek, encrypted_payload,
                   payload_version, created_at, updated_at
            FROM entries
            ORDER BY updated_at DESC, id ASC
            ",
        )?;

        let rows = statement.query_map([], map_encrypted_credential)?;
        let mut entries = Vec::new();

        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }

    /// Полностью заменяем конверт записи после успешной проверки старого ciphertext.
    pub(super) fn update_entry(&self, entry: &EncryptedCredential) -> Result<()> {
        ensure!(
            entry.payload_version == 2,
            "Неподдерживаемая версия содержимого записи"
        );
        ensure!(!entry.wrapped_dek.is_empty(), "Пустой wrapped DEK");
        ensure!(!entry.encrypted_payload.is_empty(), "Пустой ciphertext");

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let changed = transaction.execute(
            "
            UPDATE entries
            SET record_type = ?2,
                wrapped_dek = ?3,
                encrypted_payload = ?4,
                payload_version = ?5,
                updated_at = ?6
            WHERE id = ?1
            ",
            params![
                entry.id,
                entry.record_type,
                entry.wrapped_dek,
                entry.encrypted_payload,
                entry.payload_version,
                entry.updated_at,
            ],
        )?;

        ensure!(changed == 1, "Запись не найдена для обновления");

        transaction.commit()?;
        Ok(())
    }

    /// Сохраняем имя категории только как authenticated ciphertext.
    pub(super) fn insert_category(&self, category: &EncryptedCategory) -> Result<()> {
        ensure!(
            category.payload_version == 1,
            "Неподдерживаемая версия категории"
        );
        ensure!(
            !category.encrypted_payload.is_empty(),
            "Пустой ciphertext категории"
        );

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute(
            "
            INSERT INTO categories (
                id, encrypted_payload, payload_version, sort_order, created_at, updated_at
            )
            VALUES (
                ?1, ?2, ?3,
                (SELECT COALESCE(MAX(sort_order) + 1, 0) FROM categories),
                ?4, ?5
            )
            ",
            params![
                category.id,
                category.encrypted_payload,
                category.payload_version,
                category.created_at,
                category.updated_at,
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Возвращаем категории в порядке их создания, не расшифровывая данные в репозитории.
    pub(super) fn list_categories(&self) -> Result<Vec<EncryptedCategory>> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;
        let mut statement = connection.prepare(
            "
            SELECT id, encrypted_payload, payload_version, created_at, updated_at
            FROM categories
            ORDER BY sort_order ASC, created_at ASC, id ASC
            ",
        )?;
        let rows = statement.query_map([], map_encrypted_category)?;
        let mut categories = Vec::new();
        for row in rows {
            categories.push(row?);
        }
        Ok(categories)
    }

    /// Атомарно переносим записи и обновляем либо удаляем зашифрованную категорию.
    pub(super) fn apply_category_change(
        &self,
        replacements: &[EncryptedCredential],
        category_update: Option<&EncryptedCategory>,
        category_delete_id: Option<&str>,
    ) -> Result<()> {
        ensure!(
            category_update.is_some() ^ category_delete_id.is_some(),
            "Операция должна обновлять или удалять ровно одну категорию"
        );

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        for entry in replacements {
            ensure!(
                entry.payload_version == 2
                    && !entry.wrapped_dek.is_empty()
                    && !entry.encrypted_payload.is_empty(),
                "Некорректный зашифрованный конверт записи"
            );
            let changed = transaction.execute(
                "UPDATE entries SET record_type = ?2, wrapped_dek = ?3, encrypted_payload = ?4, payload_version = ?5, updated_at = ?6 WHERE id = ?1",
                params![entry.id, entry.record_type, entry.wrapped_dek, entry.encrypted_payload, entry.payload_version, entry.updated_at],
            )?;
            ensure!(changed == 1, "Запись не найдена при переносе категории");
        }

        if let Some(category) = category_update {
            ensure!(
                category.payload_version == 1 && !category.encrypted_payload.is_empty(),
                "Некорректный ciphertext категории"
            );
            let changed = transaction.execute(
                "UPDATE categories SET encrypted_payload = ?2, payload_version = ?3, updated_at = ?4 WHERE id = ?1",
                params![category.id, category.encrypted_payload, category.payload_version, category.updated_at],
            )?;
            ensure!(changed == 1, "Категория не найдена для переименования");
        }

        if let Some(category_id) = category_delete_id {
            let changed =
                transaction.execute("DELETE FROM categories WHERE id = ?1", [category_id])?;
            ensure!(changed == 1, "Категория не найдена для удаления");
        }

        transaction.commit()?;
        Ok(())
    }

    /// Добавляем тег в независимый каталог; в SQLite записывается только ciphertext.
    pub(super) fn insert_tag(&self, tag: &EncryptedTag) -> Result<()> {
        ensure!(
            tag.payload_version == 1 && !tag.encrypted_payload.is_empty(),
            "Некорректный ciphertext тега"
        );
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute("INSERT INTO tags (id, encrypted_payload, payload_version, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(sort_order) + 1, 0) FROM tags), ?4, ?5)", params![tag.id, tag.encrypted_payload, tag.payload_version, tag.created_at, tag.updated_at])?;
        transaction.commit()?;
        Ok(())
    }

    /// Импортируем legacy-теги одной транзакцией, не перезаписывая существующие ID.
    pub(super) fn insert_tags_if_missing(&self, tags: &[EncryptedTag]) -> Result<usize> {
        if tags.is_empty() {
            return Ok(0);
        }

        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut inserted = 0usize;

        for tag in tags {
            ensure!(
                tag.payload_version == 1 && !tag.encrypted_payload.is_empty(),
                "Некорректный ciphertext импортируемого тега"
            );
            inserted += transaction.execute(
                "INSERT OR IGNORE INTO tags (id, encrypted_payload, payload_version, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(sort_order) + 1, 0) FROM tags), ?4, ?5)",
                params![tag.id, tag.encrypted_payload, tag.payload_version, tag.created_at, tag.updated_at],
            )?;
        }

        transaction.commit()?;
        Ok(inserted)
    }

    /// Получаем список зашифрованных тегов в пользовательском порядке.
    pub(super) fn list_tags(&self) -> Result<Vec<EncryptedTag>> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;
        let mut statement = connection.prepare("SELECT id, encrypted_payload, payload_version, created_at, updated_at FROM tags ORDER BY sort_order ASC, created_at ASC, id ASC")?;
        let rows = statement.query_map([], map_encrypted_tag)?;
        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }

    /// Сохраняем только ciphertext разрешённого origin.
    pub(super) fn insert_browser_site(&self, site: &EncryptedBrowserSite) -> Result<()> {
        ensure!(
            site.payload_version == 1 && !site.encrypted_payload.is_empty(),
            "Некорректный ciphertext разрешённого сайта"
        );
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute(
            "INSERT INTO browser_autofill_sites (id, encrypted_payload, payload_version, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![site.id, site.encrypted_payload, site.payload_version, site.created_at, site.updated_at],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Читаем список зашифрованных разрешений без раскрытия origin на уровне SQLite.
    pub(super) fn list_browser_sites(&self) -> Result<Vec<EncryptedBrowserSite>> {
        let connection = self.open_existing_connection()?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;
        let mut statement = connection.prepare(
            "SELECT id, encrypted_payload, payload_version, created_at, updated_at FROM browser_autofill_sites ORDER BY created_at ASC, id ASC",
        )?;
        let rows = statement.query_map([], map_encrypted_browser_site)?;
        let mut sites = Vec::new();
        for row in rows {
            sites.push(row?);
        }
        Ok(sites)
    }

    /// Удаляем разрешение по ID в отдельной атомарной транзакции.
    pub(super) fn delete_browser_site(&self, id: &str) -> Result<()> {
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = transaction.execute(
            "DELETE FROM browser_autofill_sites WHERE id = ?1",
            [id],
        )?;
        ensure!(changed == 1, "Разрешённый сайт не найден");
        transaction.commit()?;
        Ok(())
    }

    /// Атомарно обновляем связанные записи и сам тег либо удаляем тег из каталога.
    pub(super) fn apply_tag_change(
        &self,
        replacements: &[EncryptedCredential],
        tag_update: Option<&EncryptedTag>,
        tag_delete_id: Option<&str>,
    ) -> Result<()> {
        ensure!(
            tag_update.is_some() ^ tag_delete_id.is_some(),
            "Операция должна обновлять или удалять один тег"
        );
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for entry in replacements {
            ensure!(
                entry.payload_version == 2
                    && !entry.wrapped_dek.is_empty()
                    && !entry.encrypted_payload.is_empty(),
                "Некорректный зашифрованный конверт записи"
            );
            let changed = transaction.execute("UPDATE entries SET record_type = ?2, wrapped_dek = ?3, encrypted_payload = ?4, payload_version = ?5, updated_at = ?6 WHERE id = ?1", params![entry.id, entry.record_type, entry.wrapped_dek, entry.encrypted_payload, entry.payload_version, entry.updated_at])?;
            ensure!(changed == 1, "Запись не найдена при синхронизации тега");
        }
        if let Some(tag) = tag_update {
            ensure!(
                tag.payload_version == 1 && !tag.encrypted_payload.is_empty(),
                "Некорректный ciphertext тега"
            );
            let changed = transaction.execute("UPDATE tags SET encrypted_payload = ?2, payload_version = ?3, updated_at = ?4 WHERE id = ?1", params![tag.id, tag.encrypted_payload, tag.payload_version, tag.updated_at])?;
            ensure!(changed == 1, "Тег не найден для обновления");
        }
        if let Some(id) = tag_delete_id {
            let changed = transaction.execute("DELETE FROM tags WHERE id = ?1", [id])?;
            ensure!(changed == 1, "Тег не найден для удаления");
        }
        transaction.commit()?;
        Ok(())
    }

    /// Обновляем несколько зашифрованных записей в одной транзакции.
    pub(super) fn apply_entry_changes(&self, replacements: &[EncryptedCredential]) -> Result<()> {
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for entry in replacements {
            ensure!(
                entry.payload_version == 2
                    && !entry.wrapped_dek.is_empty()
                    && !entry.encrypted_payload.is_empty(),
                "Некорректный зашифрованный конверт записи"
            );
            let changed = transaction.execute(
                "UPDATE entries SET record_type = ?2, wrapped_dek = ?3, encrypted_payload = ?4, payload_version = ?5, updated_at = ?6 WHERE id = ?1",
                params![entry.id, entry.record_type, entry.wrapped_dek, entry.encrypted_payload, entry.payload_version, entry.updated_at],
            )?;
            ensure!(changed == 1, "Запись не найдена при обновлении тегов");
        }
        transaction.commit()?;
        Ok(())
    }

    /// Удаляем запись транзакционно и проверяем количество удалённых строк.
    pub(super) fn delete_entry(&self, id: &str) -> Result<()> {
        let mut connection = self.open_existing_connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let changed = transaction.execute("DELETE FROM entries WHERE id = ?1", [id])?;
        ensure!(changed == 1, "Запись не найдена для удаления");

        transaction.commit()?;
        Ok(())
    }
}

/// Изолированно десериализуем SQLite snapshot и проверяем текущую схему и quick_check.
fn deserialize_snapshot(snapshot: &[u8]) -> Result<Connection> {
    const SQLITE_HEADER_LENGTH: usize = 100;
    const JOURNAL_READ_VERSION_OFFSET: usize = 18;
    const JOURNAL_WRITE_VERSION_OFFSET: usize = 19;

    ensure!(
        !snapshot.is_empty() && snapshot.len() <= MAX_BACKUP_DATABASE_SIZE,
        "Размер SQLite snapshot некорректен"
    );
    ensure!(
        snapshot.len() >= SQLITE_HEADER_LENGTH && &snapshot[..16] == b"SQLite format 3\0",
        "Резервная копия не содержит корректный заголовок SQLite"
    );

    // Online Backup копирует содержимое WAL-базы в единый snapshot,
    // но сериализованный SQLite header может сохранить флаги WAL (2, 2).
    // SQLite не открывает такой образ через deserialize(), поэтому переводим
    // только временную очищаемую копию в rollback journal (1, 1).
    // Зашифрованный .vxb и исходные байты snapshot остаются неизменными.
    let mut normalized_snapshot = Zeroizing::new(snapshot.to_vec());
    let journal_read_version = normalized_snapshot[JOURNAL_READ_VERSION_OFFSET];
    let journal_write_version = normalized_snapshot[JOURNAL_WRITE_VERSION_OFFSET];

    ensure!(
        journal_read_version == journal_write_version && matches!(journal_read_version, 1 | 2),
        "Заголовок SQLite содержит неподдерживаемый режим журналирования"
    );

    if journal_read_version == 2 {
        normalized_snapshot[JOURNAL_READ_VERSION_OFFSET] = 1;
        normalized_snapshot[JOURNAL_WRITE_VERSION_OFFSET] = 1;
    }

    let mut connection = Connection::open_in_memory()
        .context("Не удалось создать SQLite memory DB для проверки резервной копии")?;
    connection
        .deserialize_read_exact(
            MAIN_DB,
            Cursor::new(normalized_snapshot.as_slice()),
            normalized_snapshot.len(),
            false,
        )
        .context("Не удалось прочитать SQLite snapshot резервной копии")?;
    validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

    Ok(connection)
}

/// Повторно проверяем ограничения до записи и после чтения настроек.
fn validate_security_settings(settings: &SecuritySettings) -> Result<()> {
    ensure!(
        (1..=120).contains(&settings.auto_lock_minutes),
        "Автоблокировка должна быть в диапазоне от 1 до 120 минут"
    );
    ensure!(
        (5..=600).contains(&settings.clipboard_clear_seconds),
        "Очистка буфера должна быть в диапазоне от 5 до 600 секунд"
    );
    Ok(())
}

/// Десериализуем только шифротекст и публичные технические поля записи.
fn map_encrypted_credential(row: &rusqlite::Row<'_>) -> rusqlite::Result<EncryptedCredential> {
    Ok(EncryptedCredential {
        id: row.get(0)?,
        record_type: row.get(1)?,
        wrapped_dek: row.get(2)?,
        encrypted_payload: row.get(3)?,
        payload_version: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

/// Десериализуем зашифрованное разрешение браузерного origin.
fn map_encrypted_browser_site(row: &rusqlite::Row<'_>) -> rusqlite::Result<EncryptedBrowserSite> {
    Ok(EncryptedBrowserSite {
        id: row.get(0)?,
        encrypted_payload: row.get(1)?,
        payload_version: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

/// Десериализуем ciphertext и технические поля глобального тега.
fn map_encrypted_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<EncryptedTag> {
    Ok(EncryptedTag {
        id: row.get(0)?,
        encrypted_payload: row.get(1)?,
        payload_version: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

/// Десериализуем только ciphertext и технические поля пользовательской категории.
fn map_encrypted_category(row: &rusqlite::Row<'_>) -> rusqlite::Result<EncryptedCategory> {
    Ok(EncryptedCategory {
        id: row.get(0)?,
        encrypted_payload: row.get(1)?,
        payload_version: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

/// Применяем настройки безопасности к каждому соединению SQLite.
fn configure_connection(connection: &Connection) -> Result<()> {
    connection.busy_timeout(Duration::from_secs(5))?;

    connection.pragma_update(None, "foreign_keys", "ON")?;

    connection.pragma_update(None, "secure_delete", "ON")?;

    connection.pragma_update(None, "trusted_schema", "OFF")?;

    connection.pragma_update(None, "synchronous", "FULL")?;

    Ok(())
}

/// Каждая миграция и обновление user_version фиксируются одной транзакцией.
fn apply_migrations(connection: &mut Connection) -> Result<()> {
    let current_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 0 {
        bail!("База SQLite содержит некорректную версию схемы");
    }

    if current_version > CURRENT_SCHEMA_VERSION {
        bail!(
            "Версия схемы базы ({current_version}) новее поддерживаемой ({CURRENT_SCHEMA_VERSION}); автоматический downgrade запрещён"
        );
    }

    let mut version = current_version;

    if version == 0 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(INITIAL_MIGRATION)?;
        transaction.pragma_update(None, "user_version", 1_i64)?;
        transaction.commit()?;
        version = 1;
    }

    if version == 1 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(ENVELOPE_MIGRATION)?;
        transaction.pragma_update(None, "user_version", 2_i64)?;
        transaction.commit()?;
        version = 2;
    }

    if version == 2 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(SESSION_SECURITY_MIGRATION)?;
        // Сначала фиксируем версию 3; версия 4 выставляется только после создания tags.
        transaction.pragma_update(None, "user_version", 3_i64)?;
        transaction.commit()?;
        version = 3;
    }

    if version == 3 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(TAG_CATALOG_MIGRATION)?;
        transaction.pragma_update(None, "user_version", 4_i64)?;
        transaction.commit()?;
        version = 4;
    }

    if version == 4 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(TAG_ID_COMPAT_MIGRATION)?;
        transaction.pragma_update(None, "user_version", 5_i64)?;
        transaction.commit()?;
        version = 5;
    }

    if version == 5 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(BROWSER_AUTOFILL_MIGRATION)?;
        transaction.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION)?;
        transaction.commit()?;
        version = CURRENT_SCHEMA_VERSION;
    }

    ensure!(
        version == CURRENT_SCHEMA_VERSION,
        "Не удалось применить все миграции SQLite"
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        BROWSER_AUTOFILL_MIGRATION, CURRENT_SCHEMA_VERSION, ENVELOPE_MIGRATION,
        INITIAL_MIGRATION, SESSION_SECURITY_MIGRATION, TAG_CATALOG_MIGRATION,
        TAG_ID_COMPAT_MIGRATION, apply_migrations,
    };

    use crate::vault::validation::validate_schema;

    use anyhow::Result;
    use rusqlite::Connection;

    #[test]
    fn initial_migration_is_transactional_and_idempotent() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        apply_migrations(&mut connection)?;
        apply_migrations(&mut connection)?;

        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

        assert_eq!(version, CURRENT_SCHEMA_VERSION);

        Ok(())
    }

    #[test]
    fn entry_and_category_payloads_are_stored_as_blobs() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        apply_migrations(&mut connection)?;

        let mut statement = connection.prepare("PRAGMA table_info(entries)")?;

        let entry_columns = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        assert!(
            entry_columns
                .iter()
                .any(|column| column == "encrypted_payload")
        );

        assert!(!entry_columns.iter().any(|column| column == "password"));

        assert!(!entry_columns.iter().any(|column| column == "username"));

        assert!(!entry_columns.iter().any(|column| column == "title"));
        assert!(entry_columns.iter().any(|column| column == "record_type"));
        assert!(entry_columns.iter().any(|column| column == "wrapped_dek"));

        let payload_type: String = connection.query_row(
            "
            SELECT type
            FROM pragma_table_info('entries')
            WHERE name = 'encrypted_payload'
            ",
            [],
            |row| row.get(0),
        )?;

        assert_eq!(payload_type.to_ascii_uppercase(), "BLOB");

        Ok(())
    }

    #[test]
    fn version_one_database_upgrades_to_envelope_schema() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;
        connection.execute_batch(INITIAL_MIGRATION)?;
        connection.pragma_update(None, "user_version", 1_i64)?;

        apply_migrations(&mut connection)?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        assert_eq!(version, CURRENT_SCHEMA_VERSION);

        let wrapped_dek_exists: i64 = connection.query_row(
            "
            SELECT EXISTS(
                SELECT 1 FROM pragma_table_info('entries') WHERE name = 'wrapped_dek'
            )
            ",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(wrapped_dek_exists, 1);
        assert!(ENVELOPE_MIGRATION.contains("wrapped_dek BLOB"));
        assert!(SESSION_SECURITY_MIGRATION.contains("CREATE TABLE security_settings"));
        assert!(TAG_CATALOG_MIGRATION.contains("CREATE TABLE tags"));
        assert!(TAG_ID_COMPAT_MIGRATION.contains("CHECK (length(id) IN (32, 36))"));
        assert!(BROWSER_AUTOFILL_MIGRATION.contains("CREATE TABLE browser_autofill_sites"));
        assert!(BROWSER_AUTOFILL_MIGRATION.contains("encrypted_payload BLOB"));

        Ok(())
    }

    #[test]
    fn version_two_database_upgrades_to_security_settings_schema() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;
        connection.execute_batch(INITIAL_MIGRATION)?;
        connection.pragma_update(None, "user_version", 1_i64)?;
        connection.execute_batch(ENVELOPE_MIGRATION)?;
        connection.pragma_update(None, "user_version", 2_i64)?;

        apply_migrations(&mut connection)?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let defaults: (i64, i64, i64) = connection.query_row(
            "
            SELECT auto_lock_minutes, lock_on_minimize, clipboard_clear_seconds
            FROM security_settings WHERE singleton_id = 1
            ",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

        assert_eq!(defaults, (5, 1, 30));
        Ok(())
    }

    #[test]
    fn version_four_database_preserves_existing_tags_and_accepts_legacy_uuid_ids() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;
        connection.execute_batch(INITIAL_MIGRATION)?;
        connection.pragma_update(None, "user_version", 1_i64)?;
        connection.execute_batch(ENVELOPE_MIGRATION)?;
        connection.pragma_update(None, "user_version", 2_i64)?;
        connection.execute_batch(SESSION_SECURITY_MIGRATION)?;
        connection.pragma_update(None, "user_version", 3_i64)?;
        connection.execute_batch(TAG_CATALOG_MIGRATION)?;
        connection.pragma_update(None, "user_version", 4_i64)?;

        let old_id = "00000000000000000000000000000001";
        let old_ciphertext = [0x91_u8, 0x27, 0x5a];
        connection.execute(
            "
            INSERT INTO tags (
                id, encrypted_payload, payload_version, sort_order, created_at, updated_at
            )
            VALUES (?1, ?2, 1, 0, 1, 1)
            ",
            rusqlite::params![old_id, old_ciphertext.as_slice()],
        )?;

        apply_migrations(&mut connection)?;
        validate_schema(&connection, CURRENT_SCHEMA_VERSION)?;

        let migrated_ciphertext: Vec<u8> = connection.query_row(
            "SELECT encrypted_payload FROM tags WHERE id = ?1",
            [old_id],
            |row| row.get(0),
        )?;
        assert_eq!(migrated_ciphertext, old_ciphertext);

        let legacy_uuid = "00000000-0000-0000-0000-000000000001";
        connection.execute(
            "
            INSERT INTO tags (
                id, encrypted_payload, payload_version, sort_order, created_at, updated_at
            )
            VALUES (?1, X'01', 1, 1, 1, 1)
            ",
            [legacy_uuid],
        )?;

        let count: i64 = connection.query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))?;
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        assert_eq!(count, 2);
        assert_eq!(version, CURRENT_SCHEMA_VERSION);

        Ok(())
    }

    #[test]
    fn migration_refuses_to_downgrade_a_newer_schema() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        connection.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION + 1)?;

        let error =
            apply_migrations(&mut connection).expect_err("Новая версия схемы должна отклоняться");

        assert!(error.to_string().contains("новее"));

        Ok(())
    }

    #[test]
    fn initial_migration_contains_only_encrypted_user_payload_columns() {
        assert!(INITIAL_MIGRATION.contains("encrypted_payload BLOB"));

        assert!(!INITIAL_MIGRATION.contains("password TEXT"));

        assert!(!INITIAL_MIGRATION.contains("username TEXT"));

        assert!(!INITIAL_MIGRATION.contains("title TEXT"));
    }
}
