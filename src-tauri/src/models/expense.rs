//! Models for Expense Management ("Gestion des charges", Phase 18).
//!
//! There is deliberately no `expenses` table: a charge **is** a
//! `financial_transactions` row with `type = 'EXPENSE'` and
//! `source_type = 'OTHER'` (migration 0011 reserved exactly this), so
//! the existing ledger, the existing reports and `net_balance =
//! total_revenue - total_expenses` (CLAUDE.md rule 107) keep working
//! unchanged — a second ledger would have created a second source of
//! truth for the same money. These types are read/write projections of
//! that one table, never a table-backed model of their own.
//!
//! Amounts stay `f64`/`REAL`, matching every other money column in this
//! project (`financial_transactions.amount`, `child_subscriptions.*`);
//! introducing integer cents for this one feature would make it
//! inconsistent with the ledger it shares.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// `ACTIVE` counts in every total; `CANCELLED` is retained (visible,
/// auditable) but never counted. Rows are never hard-deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum ExpenseStatus {
    Active,
    Cancelled,
}

impl ExpenseStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            ExpenseStatus::Active => "ACTIVE",
            ExpenseStatus::Cancelled => "CANCELLED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ACTIVE" => Ok(ExpenseStatus::Active),
            "CANCELLED" => Ok(ExpenseStatus::Cancelled),
            other => Err(format!("invalid status '{other}': expected ACTIVE or CANCELLED")),
        }
    }
}

impl ToSql for ExpenseStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for ExpenseStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        ExpenseStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// The human-readable reference shown for a charge, e.g. `CHG-000042`.
/// Derived from the row's own backend-generated, never-reused primary
/// key (`financial_transactions` has never had a separate business
/// reference column, and adding one for only the expense rows would
/// make that one table inconsistent with itself) — formatting only,
/// never stored, never accepted from the frontend.
pub(crate) fn format_reference(id: i64) -> String {
    format!("CHG-{id:06}")
}

/// One charge, as the Charges page shows it. `invoice_attachment_path`
/// is intentionally absent: only the original file *name* is ever sent
/// to the frontend (CLAUDE.md rule 68's same "never leak local
/// filesystem structure" reasoning).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Expense {
    pub id: i64,
    pub reference: String,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    /// Whether the category is currently selectable — a charge on an
    /// inactive category still resolves its name.
    pub category_is_active: bool,
    pub expense_date: String,
    pub amount: f64,
    pub label: String,
    pub supplier: Option<String>,
    pub invoice_number: Option<String>,
    pub notes: Option<String>,
    pub status: ExpenseStatus,
    /// `CASH` / `BANK_TRANSFER` / `CARD` / `OTHER`, or `None` when not
    /// specified (every pre-Phase-19 charge). Only `CASH` affects the
    /// physical cash register.
    pub payment_method: Option<String>,
    pub has_attachment: bool,
    pub attachment_name: Option<String>,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Totals over every charge matching the list's filters (not just the
/// current page) — `CANCELLED` charges are counted separately and are
/// never part of `total_amount`.
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct ExpenseSummary {
    pub total_amount: f64,
    pub active_count: i64,
    pub cancelled_count: i64,
}

/// One bucket of the "Charges par catégorie" breakdown — `ACTIVE`
/// charges only, aggregated in SQLite. `category_id: None` is a charge
/// with no category.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ExpenseCategoryBucket {
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub total_amount: f64,
    pub expense_count: i64,
}
