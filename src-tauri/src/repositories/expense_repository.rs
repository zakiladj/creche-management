//! Repository layer for Expense Management (Phase 18). A charge is a
//! `financial_transactions` row with `type = 'EXPENSE'` and `source_type
//! = 'OTHER'` — see `models/expense.rs` for why there is no separate
//! table. Every query here is scoped to exactly that pair
//! (`EXPENSE_SCOPE`), so a `CHILD_SUBSCRIPTION` revenue row can never be
//! read, edited or cancelled through this module. Pagination, search,
//! filtering, sorting and aggregation all happen in SQLite.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::financial_transaction::PaymentMethod;
use crate::models::expense::{format_reference, Expense, ExpenseCategoryBucket, ExpenseStatus, ExpenseSummary};

/// The only rows this module ever touches.
const EXPENSE_SCOPE: &str = "ft.type = 'EXPENSE' AND ft.source_type = 'OTHER'";

const BASE_FROM: &str = "FROM financial_transactions ft LEFT JOIN financial_categories fc ON fc.id = ft.category_id";

const SELECT_COLUMNS: &str = "ft.id, ft.category_id, fc.name, COALESCE(fc.is_active, 1), ft.entry_date, ft.amount, \
     COALESCE(ft.label, ''), ft.supplier, ft.invoice_number, ft.notes, ft.status, \
     ft.invoice_attachment_path IS NOT NULL, ft.invoice_attachment_name, ft.created_by, ft.created_at, ft.updated_at, ft.payment_method";

const ALLOWED_SORT_COLUMNS: &[(&str, &str)] = &[
    ("expense_date", "ft.entry_date"),
    ("amount", "ft.amount"),
    ("label", "ft.label"),
    ("category", "fc.name"),
    ("status", "ft.status"),
    ("created_at", "ft.created_at"),
];

pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS.iter().find(|(field, _)| *field == name).map(|(_, column)| *column)
}

fn map_row_to_expense(row: &Row) -> rusqlite::Result<Expense> {
    let id: i64 = row.get(0)?;
    Ok(Expense {
        id,
        reference: format_reference(id),
        category_id: row.get(1)?,
        category_name: row.get(2)?,
        category_is_active: row.get::<_, i64>(3)? != 0,
        expense_date: row.get(4)?,
        amount: row.get(5)?,
        label: row.get(6)?,
        supplier: row.get(7)?,
        invoice_number: row.get(8)?,
        notes: row.get(9)?,
        status: row.get(10)?,
        has_attachment: row.get::<_, i64>(11)? != 0,
        attachment_name: row.get(12)?,
        created_by: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
        payment_method: row.get::<_, Option<PaymentMethod>>(16)?.map(|method| method.as_str().to_string()),
    })
}

/// Already-validated editable fields of a charge, built by the service.
pub(crate) struct ExpenseFields {
    pub category_id: i64,
    pub expense_date: String,
    pub amount: f64,
    pub label: String,
    pub supplier: Option<String>,
    pub invoice_number: Option<String>,
    pub notes: Option<String>,
    pub payment_method: Option<PaymentMethod>,
}

pub(crate) fn create_expense(conn: &Connection, fields: &ExpenseFields) -> rusqlite::Result<Expense> {
    conn.execute(
        "INSERT INTO financial_transactions (
            type, category_id, amount, entry_date, source_type, source_id, payment_method,
            notes, label, supplier, invoice_number, status,
            created_by, updated_by, created_at, updated_at
        ) VALUES (
            'EXPENSE', ?1, ?2, ?3, 'OTHER', NULL, ?8,
            ?4, ?5, ?6, ?7, 'ACTIVE',
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (&fields.category_id, fields.amount, &fields.expense_date, &fields.notes, &fields.label, &fields.supplier, &fields.invoice_number, fields.payment_method),
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} {BASE_FROM} WHERE ft.id = ?1"),
        [id],
        map_row_to_expense,
    )
}

pub(crate) fn get_expense(conn: &Connection, id: i64) -> rusqlite::Result<Option<Expense>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} {BASE_FROM} WHERE ft.id = ?1 AND {EXPENSE_SCOPE}"),
        [id],
        map_row_to_expense,
    )
    .optional()
}

/// Overwrites a charge's editable fields. Returns `Ok(false)` when no
/// in-scope row has this id.
pub(crate) fn update_expense(conn: &Connection, id: i64, fields: &ExpenseFields) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE financial_transactions SET
            category_id = ?1, amount = ?2, entry_date = ?3, notes = ?4, label = ?5,
            supplier = ?6, invoice_number = ?7, payment_method = ?9,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?8 AND type = 'EXPENSE' AND source_type = 'OTHER'",
        (&fields.category_id, fields.amount, &fields.expense_date, &fields.notes, &fields.label, &fields.supplier, &fields.invoice_number, id, fields.payment_method),
    )?;
    Ok(affected > 0)
}

/// Marks a charge `CANCELLED` — never a `DELETE`.
pub(crate) fn cancel_expense(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE financial_transactions SET status = 'CANCELLED', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1 AND type = 'EXPENSE' AND source_type = 'OTHER'",
        [id],
    )?;
    Ok(affected > 0)
}

/// Stored attachment location of a charge: (relative path, original name).
pub(crate) fn get_attachment(conn: &Connection, id: i64) -> rusqlite::Result<Option<(String, String)>> {
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT invoice_attachment_path, invoice_attachment_name FROM financial_transactions
             WHERE id = ?1 AND type = 'EXPENSE' AND source_type = 'OTHER'",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(row.and_then(|(path, name)| match (path, name) {
        (Some(path), Some(name)) => Some((path, name)),
        _ => None,
    }))
}

/// Sets (`Some`) or clears (`None`) a charge's attachment metadata.
pub(crate) fn set_attachment(conn: &Connection, id: i64, attachment: Option<(&str, &str)>) -> rusqlite::Result<bool> {
    let (path, name) = match attachment {
        Some((path, name)) => (Some(path), Some(name)),
        None => (None, None),
    };
    let affected = conn.execute(
        "UPDATE financial_transactions SET invoice_attachment_path = ?1, invoice_attachment_name = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?3 AND type = 'EXPENSE' AND source_type = 'OTHER'",
        (path, name, id),
    )?;
    Ok(affected > 0)
}

/// Already-validated list/summary filters.
#[derive(Debug, Default, Clone)]
pub(crate) struct ExpenseFilter {
    pub search: Option<String>,
    /// Set when the search text is a reference like `CHG-000042`.
    pub search_id: Option<i64>,
    pub category_id: Option<i64>,
    pub status: Option<ExpenseStatus>,
    pub supplier: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

pub(crate) struct ExpenseListFilter {
    pub filter: ExpenseFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

fn build_conditions(filter: &ExpenseFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = vec![EXPENSE_SCOPE.to_string()];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(search) = &filter.search {
        let pattern = format!("%{}%", escape_like(search));
        let mut clause = "(ft.label LIKE ? ESCAPE '\\' OR ft.supplier LIKE ? ESCAPE '\\' OR ft.invoice_number LIKE ? ESCAPE '\\'".to_string();
        for _ in 0..3 {
            params.push(Box::new(pattern.clone()));
        }
        if let Some(id) = filter.search_id {
            clause.push_str(" OR ft.id = ?");
            params.push(Box::new(id));
        }
        clause.push(')');
        conditions.push(clause);
    }
    if let Some(category_id) = filter.category_id {
        conditions.push("ft.category_id = ?".to_string());
        params.push(Box::new(category_id));
    }
    if let Some(status) = filter.status {
        conditions.push("ft.status = ?".to_string());
        params.push(Box::new(status));
    }
    if let Some(supplier) = &filter.supplier {
        conditions.push("ft.supplier LIKE ? ESCAPE '\\'".to_string());
        params.push(Box::new(format!("%{}%", escape_like(supplier))));
    }
    if let Some(date_from) = &filter.date_from {
        conditions.push("ft.entry_date >= ?".to_string());
        params.push(Box::new(date_from.clone()));
    }
    if let Some(date_to) = &filter.date_to {
        conditions.push("ft.entry_date <= ?".to_string());
        params.push(Box::new(date_to.clone()));
    }
    (conditions, params)
}

pub(crate) fn list_expenses(conn: &Connection, filter: &ExpenseListFilter) -> rusqlite::Result<(Vec<Expense>, i64)> {
    let (conditions, mut params) = build_conditions(&filter.filter);
    let where_sql = format!("WHERE {}", conditions.join(" AND "));

    let total_items: i64 = conn.query_row(
        &format!("SELECT COUNT(*) {BASE_FROM} {where_sql}"),
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let sql = format!(
        "SELECT {SELECT_COLUMNS} {BASE_FROM} {where_sql} ORDER BY {} {}, ft.id DESC LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_expense)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((items, total_items))
}

/// Totals over every charge matching `filter` (whole result set, not
/// one page). `total_amount` only ever sums `ACTIVE` rows.
pub(crate) fn get_expense_summary(conn: &Connection, filter: &ExpenseFilter) -> rusqlite::Result<ExpenseSummary> {
    let (conditions, params) = build_conditions(filter);
    let where_sql = format!("WHERE {}", conditions.join(" AND "));
    let sql = format!(
        "SELECT COALESCE(SUM(CASE WHEN ft.status = 'ACTIVE' THEN ft.amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN ft.status = 'ACTIVE' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN ft.status = 'CANCELLED' THEN 1 ELSE 0 END), 0)
         {BASE_FROM} {where_sql}"
    );
    conn.query_row(&sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
        Ok(ExpenseSummary { total_amount: row.get(0)?, active_count: row.get(1)?, cancelled_count: row.get(2)? })
    })
}

/// "Charges par catégorie": `ACTIVE` charges only, `GROUP BY` in SQLite,
/// largest first. One query — no per-row category lookup.
pub(crate) fn get_expense_by_category(conn: &Connection, date_from: Option<&str>, date_to: Option<&str>) -> rusqlite::Result<Vec<ExpenseCategoryBucket>> {
    let mut conditions = vec![EXPENSE_SCOPE.to_string(), "ft.status = 'ACTIVE'".to_string()];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    if let Some(date_from) = date_from {
        conditions.push("ft.entry_date >= ?".to_string());
        params.push(Box::new(date_from.to_string()));
    }
    if let Some(date_to) = date_to {
        conditions.push("ft.entry_date <= ?".to_string());
        params.push(Box::new(date_to.to_string()));
    }
    let sql = format!(
        "SELECT ft.category_id, fc.name, COALESCE(SUM(ft.amount), 0), COUNT(*)
         {BASE_FROM} WHERE {}
         GROUP BY ft.category_id
         ORDER BY SUM(ft.amount) DESC, fc.name",
        conditions.join(" AND ")
    );
    let mut statement = conn.prepare(&sql)?;
    let buckets = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
            Ok(ExpenseCategoryBucket { category_id: row.get(0)?, category_name: row.get(1)?, total_amount: row.get(2)?, expense_count: row.get(3)? })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(buckets)
}
