use std::{
    path::PathBuf,
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{
    Connection,
    OpenFlags,
    OptionalExtension,
    TransactionBehavior,
    params,
};

use super::{
    models::{
        VaultMetadata,
        VaultStorageState,
    },
    validation::validate_schema,
};

const CURRENT_SCHEMA_VERSION: i64 = 1;

const INITIAL_MIGRATION: &str =
    include_str!("../../migrations/0001_initial.sql");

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

        let mut connection = Connection::open(&database_path)
            .context("Не удалось создать локальную базу SQLite")?;

        configure_connection(&connection)?;

        connection.pragma_update(None, "journal_mode", "WAL")?;

        apply_migrations(&mut connection)?;

        validate_schema(
            &connection,
            CURRENT_SCHEMA_VERSION,
        )?;

        Ok(Self { database_path })
    }

    /// Открываем существующую БД без SQLITE_OPEN_CREATE.
    fn open_existing_connection(&self) -> Result<Connection> {
        let connection = Connection::open_with_flags(
            &self.database_path,
            OpenFlags::SQLITE_OPEN_READ_WRITE,
        )
        .context("Не удалось открыть существующую базу SQLite")?;

        configure_connection(&connection)?;

        Ok(connection)
    }

    /// Получаем реальное состояние хранилища.
    pub(super) fn read_state(&self) -> Result<VaultStorageState> {
        let connection = self.open_existing_connection()?;

        validate_schema(
            &connection,
            CURRENT_SCHEMA_VERSION,
        )?;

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
    pub(super) fn read_metadata(
        &self,
    ) -> Result<Option<VaultMetadata>> {
        let connection = self.open_existing_connection()?;

        validate_schema(
            &connection,
            CURRENT_SCHEMA_VERSION,
        )?;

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
    pub(super) fn insert_metadata(
        &self,
        metadata: &VaultMetadata,
    ) -> Result<()> {
        let mut connection = self.open_existing_connection()?;

        let transaction = connection.transaction_with_behavior(
            TransactionBehavior::Immediate,
        )?;

        let exists: i64 = transaction.query_row(
            "SELECT EXISTS(
                SELECT 1
                FROM vault_metadata
                WHERE singleton_id = 1
            )",
            [],
            |row| row.get(0),
        )?;

        ensure!(
            exists == 0,
            "Хранилище уже существует"
        );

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
}

/// Применяем настройки безопасности к каждому соединению SQLite.
fn configure_connection(connection: &Connection) -> Result<()> {
    connection.busy_timeout(Duration::from_secs(5))?;

    connection.pragma_update(
        None,
        "foreign_keys",
        "ON",
    )?;

    connection.pragma_update(
        None,
        "secure_delete",
        "ON",
    )?;

    connection.pragma_update(
        None,
        "trusted_schema",
        "OFF",
    )?;

    connection.pragma_update(
        None,
        "synchronous",
        "FULL",
    )?;

    Ok(())
}

/// Каждая миграция и обновление user_version фиксируются одной транзакцией.
fn apply_migrations(connection: &mut Connection) -> Result<()> {
    let current_version: i64 = connection.query_row(
        "PRAGMA user_version",
        [],
        |row| row.get(0),
    )?;

    if current_version < 0 {
        bail!("База SQLite содержит некорректную версию схемы");
    }

    if current_version > CURRENT_SCHEMA_VERSION {
        bail!(
            "Версия схемы базы ({current_version}) новее поддерживаемой ({CURRENT_SCHEMA_VERSION}); автоматический downgrade запрещён"
        );
    }

    if current_version == 0 {
        let transaction = connection.transaction()?;

        transaction.execute_batch(INITIAL_MIGRATION)?;

        transaction.pragma_update(
            None,
            "user_version",
            CURRENT_SCHEMA_VERSION,
        )?;

        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        CURRENT_SCHEMA_VERSION,
        INITIAL_MIGRATION,
        apply_migrations,
    };

    use crate::vault::validation::validate_schema;

    use anyhow::Result;
    use rusqlite::Connection;

    #[test]
    fn initial_migration_is_transactional_and_idempotent() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        apply_migrations(&mut connection)?;
        apply_migrations(&mut connection)?;

        validate_schema(
            &connection,
            CURRENT_SCHEMA_VERSION,
        )?;

        let version: i64 = connection.query_row(
            "PRAGMA user_version",
            [],
            |row| row.get(0),
        )?;

        assert_eq!(version, CURRENT_SCHEMA_VERSION);

        Ok(())
    }

    #[test]
    fn entry_and_category_payloads_are_stored_as_blobs() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        apply_migrations(&mut connection)?;

        let mut statement = connection.prepare(
            "PRAGMA table_info(entries)",
        )?;

        let entry_columns = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        assert!(
            entry_columns
                .iter()
                .any(|column| column == "encrypted_payload")
        );

        assert!(
            !entry_columns.iter().any(|column| column == "password")
        );

        assert!(
            !entry_columns.iter().any(|column| column == "username")
        );

        assert!(
            !entry_columns.iter().any(|column| column == "title")
        );

        let payload_type: String = connection.query_row(
            "
            SELECT type
            FROM pragma_table_info('entries')
            WHERE name = 'encrypted_payload'
            ",
            [],
            |row| row.get(0),
        )?;

        assert_eq!(
            payload_type.to_ascii_uppercase(),
            "BLOB"
        );

        Ok(())
    }

    #[test]
    fn migration_refuses_to_downgrade_a_newer_schema() -> Result<()> {
        let mut connection = Connection::open_in_memory()?;

        connection.pragma_update(
            None,
            "user_version",
            CURRENT_SCHEMA_VERSION + 1,
        )?;

        let error = apply_migrations(&mut connection)
            .expect_err("Новая версия схемы должна отклоняться");

        assert!(error.to_string().contains("новее"));

        Ok(())
    }

    #[test]
    fn initial_migration_contains_only_encrypted_user_payload_columns() {
        assert!(
            INITIAL_MIGRATION.contains("encrypted_payload BLOB")
        );

        assert!(
            !INITIAL_MIGRATION.contains("password TEXT")
        );

        assert!(
            !INITIAL_MIGRATION.contains("username TEXT")
        );

        assert!(
            !INITIAL_MIGRATION.contains("title TEXT")
        );
    }
}