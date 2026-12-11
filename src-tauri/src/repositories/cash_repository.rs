//! Repository layer for Cash Register Management (Phase 19). All SQL for
//! `cash_sessions` / `cash_movements` lives here. Balances are aggregated
//! in SQLite from the session's `ACTIVE` movements; the database itself
//! (partial unique index + triggers, migration 0020) guarantees one open
//! session at a time and the immutability of closed ones.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::cash::{
    round_money, CashDirection, CashMovement, CashMovementStatus, CashMovementType, CashSession, CashSessionStatus, UnassignedCashSummary,
    UnassignedCashTransaction,
};
use crate::models::expense::format_reference;
use crate::models::financial_transaction::{PaymentMethod, TransactionType};

const SESSION_SELECT: &str = "SELECT s.id, s.status, s.opened_at, s.opened_by_name, s.opening_amount, s.opening_notes,
        s.closed_at, s.closed_by_name, s.closing_notes, s.theoretical_closing_amount, s.counted_closing_amount, s.difference_amount,
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.direction = 'IN' THEN m.amount END), 0),
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.direction = 'OUT' THEN m.amount END), 0),
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.movement_type = 'PAYMENT_CASH_IN' THEN m.amount END), 0),
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.movement_type = 'EXPENSE_CASH_OUT' THEN m.amount END), 0),
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.direction = 'IN' AND m.movement_type != 'PAYMENT_CASH_IN' THEN m.amount END), 0),
        COALESCE(SUM(CASE WHEN m.status = 'ACTIVE' AND m.direction = 'OUT' AND m.movement_type != 'EXPENSE_CASH_OUT' THEN m.amount END), 0),
        COUNT(m.id)
     FROM cash_sessions s LEFT JOIN cash_movements m ON m.session_id = s.id";

fn map_session(row: &Row) -> rusqlite::Result<CashSession> {
    let status: CashSessionStatus = row.get(1)?;
    let opening_amount: f64 = row.get(4)?;
    let stored_theoretical: Option<f64> = row.get(9)?;
    let cash_in_total = round_money(row.get(12)?);
    let cash_out_total = round_money(row.get(13)?);
    let theoretical_balance = match (status, stored_theoretical) {
        (CashSessionStatus::Closed, Some(stored)) => stored,
        _ => round_money(opening_amount + cash_in_total - cash_out_total),
    };
    Ok(CashSession {
        id: row.get(0)?,
        status,
        opened_at: row.get(2)?,
        opened_by_name: row.get(3)?,
        opening_amount,
        opening_notes: row.get(5)?,
        closed_at: row.get(6)?,
        closed_by_name: row.get(7)?,
        closing_notes: row.get(8)?,
        cash_in_total,
        cash_out_total,
        payments_in_total: round_money(row.get(14)?),
        expenses_out_total: round_money(row.get(15)?),
        manual_in_total: round_money(row.get(16)?),
        manual_out_total: round_money(row.get(17)?),
        theoretical_balance,
        counted_amount: row.get(10)?,
        difference_amount: row.get(11)?,
        movement_count: row.get(18)?,
    })
}

pub(crate) fn find_open_session_id(conn: &Connection) -> rusqlite::Result<Option<i64>> {
    conn.query_row("SELECT id FROM cash_sessions WHERE status = 'OPEN'", [], |row| row.get(0)).optional()
}

pub(crate) fn get_session(conn: &Connection, id: i64) -> rusqlite::Result<Option<CashSession>> {
    conn.query_row(&format!("{SESSION_SELECT} WHERE s.id = ?1 GROUP BY s.id"), [id], map_session).optional()
}

pub(crate) fn insert_session(conn: &Connection, user_id: i64, user_name: &str, opening_amount: f64, notes: Option<&str>) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO cash_sessions (status, opened_at, opened_by_user_id, opened_by_name, opening_amount, opening_notes, created_at, updated_at)
         VALUES ('OPEN', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?1, ?2, ?3, ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (user_id, user_name, opening_amount, notes),
    )?;
    Ok(conn.last_insert_rowid())
}

pub(crate) struct ClosingFigures {
    pub cash_in_total: f64,
    pub cash_out_total: f64,
    pub theoretical: f64,
    pub counted: f64,
    pub difference: f64,
}

/// Closes an `OPEN` session. Returns `Ok(false)` when it was not open
/// (already closed / unknown), so a second closure can never overwrite
/// the first.
pub(crate) fn close_session(conn: &Connection, id: i64, user_id: i64, user_name: &str, figures: &ClosingFigures, notes: Option<&str>) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE cash_sessions SET status = 'CLOSED',
            closed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), closed_by_user_id = ?1, closed_by_name = ?2,
            closing_cash_in_total = ?3, closing_cash_out_total = ?4, theoretical_closing_amount = ?5,
            counted_closing_amount = ?6, difference_amount = ?7, closing_notes = ?8,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?9 AND status = 'OPEN'",
        (user_id, user_name, figures.cash_in_total, figures.cash_out_total, figures.theoretical, figures.counted, figures.difference, notes, id),
    )?;
    Ok(affected > 0)
}

#[derive(Debug, Default, Clone)]
pub(crate) struct SessionFilter {
    pub status: Option<CashSessionStatus>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub opened_by_user_id: Option<i64>,
    pub closed_by_user_id: Option<i64>,
}

pub(crate) struct SessionListFilter {
    pub filter: SessionFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

const SESSION_SORT_COLUMNS: &[(&str, &str)] = &[
    ("opened_at", "s.opened_at"),
    ("closed_at", "s.closed_at"),
    ("opening_amount", "s.opening_amount"),
    ("difference_amount", "s.difference_amount"),
];

pub(crate) fn resolve_session_sort_column(name: &str) -> Option<&'static str> {
    SESSION_SORT_COLUMNS.iter().find(|(field, _)| *field == name).map(|(_, column)| *column)
}

fn session_conditions(filter: &SessionFilter) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    if let Some(status) = filter.status {
        conditions.push("s.status = ?".to_string());
        params.push(Box::new(status));
    }
    if let Some(from) = &filter.date_from {
        conditions.push("date(s.opened_at) >= ?".to_string());
        params.push(Box::new(from.clone()));
    }
    if let Some(to) = &filter.date_to {
        conditions.push("date(s.opened_at) <= ?".to_string());
        params.push(Box::new(to.clone()));
    }
    if let Some(user_id) = filter.opened_by_user_id {
        conditions.push("s.opened_by_user_id = ?".to_string());
        params.push(Box::new(user_id));
    }
    if let Some(user_id) = filter.closed_by_user_id {
        conditions.push("s.closed_by_user_id = ?".to_string());
        params.push(Box::new(user_id));
    }
    let where_sql = if conditions.is_empty() { String::new() } else { format!("WHERE {}", conditions.join(" AND ")) };
    (where_sql, params)
}

pub(crate) fn list_sessions(conn: &Connection, list: &SessionListFilter) -> rusqlite::Result<(Vec<CashSession>, i64)> {
    let (where_sql, mut params) = session_conditions(&list.filter);
    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM cash_sessions s {where_sql}"),
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (list.page.saturating_sub(1)) as i64 * list.page_size as i64;
    params.push(Box::new(list.page_size as i64));
    params.push(Box::new(offset));
    let sql = format!(
        "{SESSION_SELECT} {where_sql} GROUP BY s.id ORDER BY {} {}, s.id DESC LIMIT ? OFFSET ?",
        list.sort_column, list.sort_direction
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_session)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((items, total))
}

// --- Movements ---

pub(crate) struct NewMovement<'a> {
    pub session_id: i64,
    pub movement_type: CashMovementType,
    pub amount: f64,
    pub financial_transaction_id: Option<i64>,
    pub reason: Option<&'a str>,
    pub notes: Option<&'a str>,
    pub user_id: i64,
    pub user_name: &'a str,
}

/// Inserts a movement. For a linked movement the `UNIQUE` index on
/// `financial_transaction_id` is the real duplicate guard: a second
/// insert for the same transaction is silently skipped (`Ok(None)`).
pub(crate) fn insert_movement(conn: &Connection, movement: &NewMovement) -> rusqlite::Result<Option<i64>> {
    let affected = conn.execute(
        "INSERT INTO cash_movements (
            session_id, movement_type, direction, amount, financial_transaction_id, reason, notes, status,
            occurred_at, created_by_user_id, created_by_name, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'ACTIVE',
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?8, ?9, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(financial_transaction_id) DO NOTHING",
        (
            movement.session_id,
            movement.movement_type,
            movement.movement_type.direction(),
            movement.amount,
            movement.financial_transaction_id,
            movement.reason,
            movement.notes,
            movement.user_id,
            movement.user_name,
        ),
    )?;
    Ok(if affected > 0 { Some(conn.last_insert_rowid()) } else { None })
}

/// What the service needs to know about one movement.
pub(crate) struct MovementRef {
    pub id: i64,
    pub session_id: i64,
    pub session_status: CashSessionStatus,
    pub movement_type: CashMovementType,
    pub status: CashMovementStatus,
    pub amount: f64,
}

const MOVEMENT_REF_SELECT: &str = "SELECT m.id, m.session_id, s.status, m.movement_type, m.status, m.amount
     FROM cash_movements m JOIN cash_sessions s ON s.id = m.session_id";

fn map_movement_ref(row: &Row) -> rusqlite::Result<MovementRef> {
    Ok(MovementRef { id: row.get(0)?, session_id: row.get(1)?, session_status: row.get(2)?, movement_type: row.get(3)?, status: row.get(4)?, amount: row.get(5)? })
}

pub(crate) fn get_movement_ref(conn: &Connection, id: i64) -> rusqlite::Result<Option<MovementRef>> {
    conn.query_row(&format!("{MOVEMENT_REF_SELECT} WHERE m.id = ?1"), [id], map_movement_ref).optional()
}

pub(crate) fn find_movement_by_transaction(conn: &Connection, financial_transaction_id: i64) -> rusqlite::Result<Option<MovementRef>> {
    conn.query_row(&format!("{MOVEMENT_REF_SELECT} WHERE m.financial_transaction_id = ?1"), [financial_transaction_id], map_movement_ref).optional()
}

pub(crate) fn update_linked_movement(conn: &Connection, id: i64, amount: f64, status: CashMovementStatus, cancel_reason: Option<&str>) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE cash_movements SET amount = ?1, status = ?2,
            cancelled_at = CASE WHEN ?2 = 'CANCELLED' THEN COALESCE(cancelled_at, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) ELSE NULL END,
            cancel_reason = CASE WHEN ?2 = 'CANCELLED' THEN ?3 ELSE NULL END,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?4",
        (amount, status, cancel_reason, id),
    )?;
    Ok(())
}

pub(crate) fn cancel_movement(conn: &Connection, id: i64, user_id: i64, user_name: &str, reason: Option<&str>) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE cash_movements SET status = 'CANCELLED', cancelled_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            cancelled_by_user_id = ?1, cancelled_by_name = ?2, cancel_reason = ?3, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?4 AND status = 'ACTIVE'",
        (user_id, user_name, reason, id),
    )?;
    Ok(affected > 0)
}

fn map_movement(row: &Row) -> rusqlite::Result<CashMovement> {
    let transaction_id: Option<i64> = row.get(5)?;
    let transaction_type: Option<TransactionType> = row.get(6)?;
    let label: Option<String> = row.get(7)?;
    let first_name: Option<String> = row.get(8)?;
    let last_name: Option<String> = row.get(9)?;
    let reason: Option<String> = row.get(10)?;

    let reference = transaction_id.map(|id| match transaction_type {
        Some(TransactionType::Expense) => format_reference(id),
        _ => format!("PAI-{id:06}"),
    });
    let description = match transaction_id {
        None => reason,
        Some(_) => match (label, first_name, last_name) {
            (Some(label), _, _) if !label.is_empty() => Some(label),
            (_, Some(first), Some(last)) => Some(format!("Paiement abonnement — {first} {last}")),
            _ => None,
        },
    };

    Ok(CashMovement {
        id: row.get(0)?,
        session_id: row.get(1)?,
        movement_type: row.get(2)?,
        direction: row.get(3)?,
        amount: row.get(4)?,
        reference,
        description,
        notes: row.get(11)?,
        status: row.get(12)?,
        occurred_at: row.get(13)?,
        created_by_name: row.get(14)?,
        cancelled_at: row.get(15)?,
        cancel_reason: row.get(16)?,
    })
}

const MOVEMENT_JOINS: &str = "FROM cash_movements m
     LEFT JOIN financial_transactions ft ON ft.id = m.financial_transaction_id
     LEFT JOIN child_subscriptions cs ON cs.id = ft.source_id AND ft.source_type = 'CHILD_SUBSCRIPTION'
     LEFT JOIN children c ON c.id = cs.child_id";

pub(crate) fn get_movement(conn: &Connection, id: i64) -> rusqlite::Result<Option<CashMovement>> {
    let sql = format!(
        "SELECT m.id, m.session_id, m.movement_type, m.direction, m.amount, ft.id, ft.type, ft.label, c.first_name, c.last_name,
                m.reason, m.notes, m.status, m.occurred_at, m.created_by_name, m.cancelled_at, m.cancel_reason
         {MOVEMENT_JOINS} WHERE m.id = ?1"
    );
    conn.query_row(&sql, [id], map_movement).optional()
}

pub(crate) fn list_movements(conn: &Connection, session_id: i64, page: u32, page_size: u32) -> rusqlite::Result<(Vec<CashMovement>, i64)> {
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM cash_movements WHERE session_id = ?1", [session_id], |row| row.get(0))?;
    let offset = (page.saturating_sub(1)) as i64 * page_size as i64;
    let sql = format!(
        "SELECT m.id, m.session_id, m.movement_type, m.direction, m.amount, ft.id, ft.type, ft.label, c.first_name, c.last_name,
                m.reason, m.notes, m.status, m.occurred_at, m.created_by_name, m.cancelled_at, m.cancel_reason
         {MOVEMENT_JOINS} WHERE m.session_id = ?1 ORDER BY m.occurred_at DESC, m.id DESC LIMIT ?2 OFFSET ?3"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map((session_id, page_size as i64, offset), map_movement)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((items, total))
}

// --- Source transactions ---

/// Just what the cash module needs to know about a ledger row.
pub(crate) struct TransactionCashInfo {
    pub transaction_type: TransactionType,
    pub is_active: bool,
    pub payment_method: Option<PaymentMethod>,
    pub amount: f64,
}

pub(crate) fn get_transaction_cash_info(conn: &Connection, transaction_id: i64) -> rusqlite::Result<Option<TransactionCashInfo>> {
    conn.query_row(
        "SELECT type, status = 'ACTIVE', payment_method, amount FROM financial_transactions WHERE id = ?1",
        [transaction_id],
        |row| Ok(TransactionCashInfo { transaction_type: row.get(0)?, is_active: row.get(1)?, payment_method: row.get(2)?, amount: row.get(3)? }),
    )
    .optional()
}

/// Ids of every ledger row recorded against one child subscription —
/// used to resync the cash effect of payments taken at assignment /
/// renewal time, where the payment path returns the subscription but
/// not the transaction id.
pub(crate) fn list_subscription_transaction_ids(conn: &Connection, child_subscription_id: i64) -> rusqlite::Result<Vec<i64>> {
    let mut statement = conn.prepare("SELECT id FROM financial_transactions WHERE source_type = 'CHILD_SUBSCRIPTION' AND source_id = ?1 ORDER BY id")?;
    let ids = statement.query_map([child_subscription_id], |row| row.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Active CASH ledger rows recorded since the register was first used that
/// have no cash movement — i.e. recorded while no session was open (or
/// whose linking failed). Reported, never auto-attached. Rows older than
/// the first session ever opened are not reported: they predate the
/// register.
pub(crate) fn list_unassigned_cash_transactions(conn: &Connection, limit: i64) -> rusqlite::Result<UnassignedCashSummary> {
    const WHERE: &str = "WHERE ft.payment_method = 'CASH' AND ft.status = 'ACTIVE' AND m.id IS NULL
         AND ft.created_at >= (SELECT MIN(opened_at) FROM cash_sessions)";
    let count: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM financial_transactions ft LEFT JOIN cash_movements m ON m.financial_transaction_id = ft.id {WHERE}"),
        [],
        |row| row.get(0),
    )?;
    let sql = format!(
        "SELECT ft.id, ft.type, ft.amount, ft.entry_date, ft.label, c.first_name, c.last_name
         FROM financial_transactions ft
         LEFT JOIN cash_movements m ON m.financial_transaction_id = ft.id
         LEFT JOIN child_subscriptions cs ON cs.id = ft.source_id AND ft.source_type = 'CHILD_SUBSCRIPTION'
         LEFT JOIN children c ON c.id = cs.child_id
         {WHERE} ORDER BY ft.id DESC LIMIT ?1"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map([limit], |row| {
            let id: i64 = row.get(0)?;
            let transaction_type: TransactionType = row.get(1)?;
            let label: Option<String> = row.get(4)?;
            let first_name: Option<String> = row.get(5)?;
            let last_name: Option<String> = row.get(6)?;
            Ok(UnassignedCashTransaction {
                transaction_id: id,
                reference: match transaction_type {
                    TransactionType::Expense => format_reference(id),
                    TransactionType::Revenue => format!("PAI-{id:06}"),
                },
                direction: match transaction_type {
                    TransactionType::Expense => CashDirection::Out,
                    TransactionType::Revenue => CashDirection::In,
                },
                amount: row.get(2)?,
                entry_date: row.get(3)?,
                description: label.filter(|value| !value.is_empty()).or_else(|| match (first_name, last_name) {
                    (Some(first), Some(last)) => Some(format!("Paiement abonnement — {first} {last}")),
                    _ => None,
                }),
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(UnassignedCashSummary { count, items })
}
