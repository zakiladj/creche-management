//! Repository layer for managing `financial_categories` (Phase 18). The
//! read-only seeded list predates this file
//! (`financial_transaction_repository::list_financial_categories`); this
//! adds create / rename / activate-deactivate. A category is never
//! deleted — it is deactivated, so every historical transaction keeps
//! resolving its category name.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::financial_category::FinancialCategory;
use crate::models::financial_transaction::TransactionType;

const SELECT_COLUMNS: &str = "id, name, type, created_at, updated_at, is_active";

fn map_row(row: &Row) -> rusqlite::Result<FinancialCategory> {
    Ok(FinancialCategory {
        id: row.get(0)?,
        name: row.get(1)?,
        category_type: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        is_active: row.get::<_, i64>(5)? != 0,
    })
}

/// Every category of one side, active first then alphabetical. Small,
/// fixed-size lookup table — no pagination (same reasoning as
/// `list_financial_categories`).
pub(crate) fn list_categories_by_type(conn: &Connection, category_type: TransactionType) -> rusqlite::Result<Vec<FinancialCategory>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM financial_categories WHERE type = ?1 ORDER BY is_active DESC, name COLLATE NOCASE"
    ))?;
    let items = statement.query_map([category_type], map_row)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

pub(crate) fn get_category(conn: &Connection, id: i64) -> rusqlite::Result<Option<FinancialCategory>> {
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM financial_categories WHERE id = ?1"), [id], map_row).optional()
}

/// Case-insensitive duplicate check within one side, optionally
/// excluding one id (a category must not collide with itself on rename).
pub(crate) fn name_exists(conn: &Connection, name: &str, category_type: TransactionType, exclude_id: Option<i64>) -> rusqlite::Result<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM financial_categories WHERE name = ?1 COLLATE NOCASE AND type = ?2 AND id != COALESCE(?3, -1)",
        (name, category_type, exclude_id),
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub(crate) fn create_category(conn: &Connection, name: &str, category_type: TransactionType) -> rusqlite::Result<FinancialCategory> {
    conn.execute(
        "INSERT INTO financial_categories (name, type, is_active, created_at, updated_at)
         VALUES (?1, ?2, 1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (name, category_type),
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM financial_categories WHERE id = ?1"), [id], map_row)
}

pub(crate) fn rename_category(conn: &Connection, id: i64, name: &str) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE financial_categories SET name = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (name, id),
    )?;
    Ok(affected > 0)
}

pub(crate) fn set_category_active(conn: &Connection, id: i64, is_active: bool) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE financial_categories SET is_active = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (is_active as i64, id),
    )?;
    Ok(affected > 0)
}
