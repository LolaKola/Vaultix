use std::collections::HashSet;

use anyhow::{Result, ensure};
use rusqlite::Connection;

// Проверяем версию, обязательные таблицы, столбцы и физическую целостность БД.
pub(super) fn validate_schema(connection: &Connection, expected_schema_version: i64) -> Result<()> {
    let schema_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    ensure!(
        schema_version == expected_schema_version,
        "Версия схемы SQLite не совпадает с ожидаемой: получено {schema_version}, ожидалось {expected_schema_version}"
    );

    let mut statement = connection.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )?;
    let table_rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    let mut tables = HashSet::new();
    for table_row in table_rows {
        tables.insert(table_row?);
    }

    for required_table in [
        "vault_metadata",
        "entries",
        "categories",
        "security_settings",
        "tags",
        "browser_autofill_sites",
    ] {
        ensure!(
            tables.contains(required_table),
            "В SQLite отсутствует обязательная таблица: {required_table}"
        );
    }

    let mut entry_columns_statement = connection.prepare("PRAGMA table_info(entries)")?;
    let entry_column_rows = entry_columns_statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut entry_columns = HashSet::new();

    for column in entry_column_rows {
        entry_columns.insert(column?);
    }

    for required_column in [
        "id",
        "record_type",
        "wrapped_dek",
        "encrypted_payload",
        "payload_version",
        "created_at",
        "updated_at",
    ] {
        ensure!(
            entry_columns.contains(required_column),
            "В таблице entries отсутствует обязательный столбец: {required_column}"
        );
    }

    let mut security_columns_statement =
        connection.prepare("PRAGMA table_info(security_settings)")?;
    let security_column_rows =
        security_columns_statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut security_columns = HashSet::new();

    for column in security_column_rows {
        security_columns.insert(column?);
    }

    for required_column in [
        "singleton_id",
        "auto_lock_minutes",
        "lock_on_minimize",
        "clipboard_clear_seconds",
        "updated_at",
    ] {
        ensure!(
            security_columns.contains(required_column),
            "В таблице security_settings отсутствует столбец: {required_column}"
        );
    }

    let mut category_columns_statement = connection.prepare("PRAGMA table_info(categories)")?;
    let category_column_rows =
        category_columns_statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut category_columns = HashSet::new();

    for column in category_column_rows {
        category_columns.insert(column?);
    }

    for required_column in [
        "id",
        "encrypted_payload",
        "payload_version",
        "sort_order",
        "created_at",
        "updated_at",
    ] {
        ensure!(
            category_columns.contains(required_column),
            "В таблице categories отсутствует обязательный столбец: {required_column}"
        );
    }

    let mut tag_statement = connection.prepare("PRAGMA table_info(tags)")?;
    let tag_rows = tag_statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut tag_columns = HashSet::new();
    for column in tag_rows {
        tag_columns.insert(column?);
    }
    for required_column in [
        "id",
        "encrypted_payload",
        "payload_version",
        "sort_order",
        "created_at",
        "updated_at",
    ] {
        ensure!(
            tag_columns.contains(required_column),
            "В таблице tags отсутствует обязательный столбец: {required_column}"
        );
    }

    let mut browser_site_statement =
        connection.prepare("PRAGMA table_info(browser_autofill_sites)")?;
    let browser_site_rows =
        browser_site_statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut browser_site_columns = HashSet::new();
    for column in browser_site_rows {
        browser_site_columns.insert(column?);
    }
    for required_column in [
        "id",
        "encrypted_payload",
        "payload_version",
        "created_at",
        "updated_at",
    ] {
        ensure!(
            browser_site_columns.contains(required_column),
            "В таблице browser_autofill_sites отсутствует столбец: {required_column}"
        );
    }

    let integrity_result: String =
        connection.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;

    ensure!(
        integrity_result == "ok",
        "SQLite не прошла проверку целостности: {integrity_result}"
    );

    Ok(())
}
