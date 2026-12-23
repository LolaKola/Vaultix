use std::collections::HashSet;

use anyhow::{ensure, Result};
use rusqlite::Connection;

// Проверяем версию, обязательные таблицы и физическую целостность БД перед использованием.
pub(super) fn validate_schema(
    connection: &Connection,
    expected_schema_version: i64,
) -> Result<()> {
    let schema_version: i64 =
        connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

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

    for required_table in ["vault_metadata", "entries", "categories"] {
        ensure!(
            tables.contains(required_table),
            "В SQLite отсутствует обязательная таблица: {required_table}"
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
