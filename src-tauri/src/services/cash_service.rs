//! Service layer for Cash Register Management (Phase 19).
//!
//! Business rules (see also CLAUDE.md rules 199-207):
//! - Cash balance is liquidity, not profit. The opening fund, manual
//!   movements, deposits and withdrawals never touch Revenus / Charges;
//!   only a real ledger row (a payment or a charge) is revenue/expense.
//! - Only transactions paid in `CASH` affect the register. They are
//!   *linked* (`financial_transaction_id`, unique) — never duplicated.
//! - One OPEN session at a time (partial unique index + service check);
//!   OPEN -> CLOSED, never reopened. A closed session and its movements
//!   are immutable (database triggers); its closing figures are a stored
//!   snapshot.
//! - A cash transaction recorded while no session is open is not
//!   silently attached anywhere: it is reported as "non affectée".
//! - Mutations audit themselves here, inside the same database
//!   transaction, so the audit trail can never disagree with the data.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::auth::CurrentUser;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::cash::{round_money, CashMovement, CashMovementStatus, CashMovementType, CashSession, CashSessionStatus, UnassignedCashSummary};
use crate::models::financial_transaction::{PaymentMethod, TransactionType};
use crate::models::PagedResult;
use crate::repositories::cash_repository::{self, ClosingFigures, NewMovement, SessionFilter, SessionListFilter};
use crate::repositories::user_repository;
use crate::services::audit_service;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const MAX_AMOUNT: f64 = 1_000_000_000_000.0;
const MAX_NOTES_LENGTH: usize = 1000;
const MAX_REASON_LENGTH: usize = 200;
const UNASSIGNED_PREVIEW_LIMIT: i64 = 20;

const AUDIT_SESSION: &str = "CASH_SESSION";
const AUDIT_MOVEMENT: &str = "CASH_MOVEMENT";

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

fn check_max_length(field: &str, value: &str, max: usize) -> Result<(), AppError> {
    if value.chars().count() > max {
        return Err(AppError::Validation(format!("{field} must be at most {max} characters")));
    }
    Ok(())
}

fn parse_iso_date(field_name: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    let invalid = || AppError::Validation(format!("{field_name} must be a valid ISO date (YYYY-MM-DD)"));
    let bytes = value.as_bytes();
    if value.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(invalid());
    }
    let year: i32 = value[0..4].parse().map_err(|_| invalid())?;
    let month: u32 = value[5..7].parse().map_err(|_| invalid())?;
    let day: u32 = value[8..10].parse().map_err(|_| invalid())?;
    if !(1..=12).contains(&month) {
        return Err(invalid());
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => if leap { 29 } else { 28 },
    };
    if day < 1 || day > days {
        return Err(invalid());
    }
    Ok(value.to_string())
}

fn user_name(conn: &Connection, user_id: i64) -> Result<String, AppError> {
    user_repository::get_user_by_id(conn, user_id)?
        .map(|user| user.full_name)
        .ok_or_else(|| AppError::Database("the authenticated user could not be resolved".to_string()))
}

fn format_amount(amount: f64) -> String {
    format!("{amount:.2} DA")
}

// --- Reads ---

pub(crate) fn get_current_session(conn: &Connection) -> Result<Option<CashSession>, AppError> {
    match cash_repository::find_open_session_id(conn)? {
        Some(id) => Ok(cash_repository::get_session(conn, id)?),
        None => Ok(None),
    }
}

pub(crate) fn get_session(conn: &Connection, id: i64) -> Result<CashSession, AppError> {
    cash_repository::get_session(conn, id)?.ok_or_else(|| AppError::NotFound(format!("cash session {id} not found")))
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ListCashSessionsInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    /// `"OPEN"` / `"CLOSED"`.
    pub status: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub opened_by_user_id: Option<i64>,
    pub closed_by_user_id: Option<i64>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

pub(crate) fn list_sessions(conn: &Connection, input: ListCashSessionsInput) -> Result<PagedResult<CashSession>, AppError> {
    let status = match normalize_optional(&input.status) {
        Some(raw) => Some(CashSessionStatus::parse(&raw).map_err(AppError::Validation)?),
        None => None,
    };
    let date_from = normalize_optional(&input.date_from).map(|raw| parse_iso_date("date_from", &raw)).transpose()?;
    let date_to = normalize_optional(&input.date_to).map(|raw| parse_iso_date("date_to", &raw)).transpose()?;
    if let (Some(from), Some(to)) = (&date_from, &date_to) {
        if from > to {
            return Err(AppError::Validation("date_from must not be after date_to".to_string()));
        }
    }
    let page = input.page.unwrap_or(DEFAULT_PAGE).max(1);
    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
    let sort_column = match normalize_optional(&input.sort_by) {
        Some(name) => cash_repository::resolve_session_sort_column(&name).ok_or_else(|| AppError::Validation(format!("unsupported sort field '{name}'")))?,
        None => "s.opened_at",
    };
    let sort_direction = match normalize_optional(&input.sort_direction).map(|raw| raw.to_ascii_uppercase()).as_deref() {
        None | Some("DESC") => "DESC",
        Some("ASC") => "ASC",
        Some(_) => return Err(AppError::Validation("sort_direction must be ASC or DESC".to_string())),
    };

    let (items, total) = cash_repository::list_sessions(
        conn,
        &SessionListFilter {
            filter: SessionFilter { status, date_from, date_to, opened_by_user_id: input.opened_by_user_id, closed_by_user_id: input.closed_by_user_id },
            sort_column,
            sort_direction,
            page,
            page_size,
        },
    )?;
    Ok(PagedResult::new(items, page, page_size, total))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ListCashMovementsInput {
    pub session_id: i64,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

pub(crate) fn list_movements(conn: &Connection, input: ListCashMovementsInput) -> Result<PagedResult<CashMovement>, AppError> {
    get_session(conn, input.session_id)?;
    let page = input.page.unwrap_or(DEFAULT_PAGE).max(1);
    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
    let (items, total) = cash_repository::list_movements(conn, input.session_id, page, page_size)?;
    Ok(PagedResult::new(items, page, page_size, total))
}

pub(crate) fn list_unassigned(conn: &Connection) -> Result<UnassignedCashSummary, AppError> {
    Ok(cash_repository::list_unassigned_cash_transactions(conn, UNASSIGNED_PREVIEW_LIMIT)?)
}

// --- Open / close ---

#[derive(Debug, Deserialize)]
pub(crate) struct OpenCashSessionInput {
    pub opening_amount: f64,
    pub notes: Option<String>,
}

pub(crate) fn open_session(conn: &Connection, current: &CurrentUser, input: OpenCashSessionInput) -> Result<CashSession, AppError> {
    if !input.opening_amount.is_finite() || input.opening_amount < 0.0 {
        return Err(AppError::Validation("opening amount must not be negative".to_string()));
    }
    if input.opening_amount > MAX_AMOUNT {
        return Err(AppError::Validation("amount is too large".to_string()));
    }
    let notes = normalize_optional(&input.notes);
    if let Some(value) = &notes {
        check_max_length("notes", value, MAX_NOTES_LENGTH)?;
    }
    let opening_amount = round_money(input.opening_amount);

    let tx = conn.unchecked_transaction()?;
    if cash_repository::find_open_session_id(&tx)?.is_some() {
        return Err(AppError::Validation("a cash session is already open".to_string()));
    }
    let name = user_name(&tx, current.id)?;
    // The partial unique index is the real guarantee; a lost race lands
    // here as a constraint error and is reported the same way.
    let id = cash_repository::insert_session(&tx, current.id, &name, opening_amount, notes.as_deref())
        .map_err(|_| AppError::Validation("a cash session is already open".to_string()))?;
    audit_service::record_event(
        &tx,
        current,
        AuditAction::Create,
        AuditModule::Finance,
        Some(AUDIT_SESSION),
        Some(id),
        Some(format!("Caisse n°{id}")),
        Some(format!("Ouverture de caisse · Fond de caisse: {}", format_amount(opening_amount))),
    )?;
    tx.commit()?;
    get_session(conn, id)
}

#[derive(Debug, Deserialize)]
pub(crate) struct CloseCashSessionInput {
    pub session_id: i64,
    pub counted_amount: f64,
    pub notes: Option<String>,
}

pub(crate) fn close_session(conn: &Connection, current: &CurrentUser, input: CloseCashSessionInput) -> Result<CashSession, AppError> {
    if !input.counted_amount.is_finite() || input.counted_amount < 0.0 {
        return Err(AppError::Validation("counted amount must not be negative".to_string()));
    }
    if input.counted_amount > MAX_AMOUNT {
        return Err(AppError::Validation("amount is too large".to_string()));
    }
    let notes = normalize_optional(&input.notes);
    if let Some(value) = &notes {
        check_max_length("notes", value, MAX_NOTES_LENGTH)?;
    }
    let counted = round_money(input.counted_amount);

    let tx = conn.unchecked_transaction()?;
    let session = get_session(&tx, input.session_id)?;
    if session.status != CashSessionStatus::Open {
        return Err(AppError::Validation("this cash session is already closed".to_string()));
    }
    let name = user_name(&tx, current.id)?;
    // The figures are computed by the database from the movements as they
    // are right now, inside this transaction — never trusted from the UI.
    let figures = ClosingFigures {
        cash_in_total: session.cash_in_total,
        cash_out_total: session.cash_out_total,
        theoretical: session.theoretical_balance,
        counted,
        difference: round_money(counted - session.theoretical_balance),
    };
    if !cash_repository::close_session(&tx, session.id, current.id, &name, &figures, notes.as_deref())? {
        return Err(AppError::Validation("this cash session is already closed".to_string()));
    }
    audit_service::record_event(
        &tx,
        current,
        AuditAction::Update,
        AuditModule::Finance,
        Some(AUDIT_SESSION),
        Some(session.id),
        Some(format!("Caisse n°{}", session.id)),
        Some(format!(
            "Clôture de caisse · Solde théorique: {} · Solde réel: {} · Écart: {}",
            format_amount(figures.theoretical),
            format_amount(figures.counted),
            format_amount(figures.difference)
        )),
    )?;
    tx.commit()?;
    get_session(conn, session.id)
}

// --- Manual movements ---

#[derive(Debug, Deserialize)]
pub(crate) struct CreateManualMovementInput {
    /// `MANUAL_CASH_IN`, `MANUAL_CASH_OUT`, `DEPOSIT`, `WITHDRAWAL`,
    /// `ADJUSTMENT_IN` or `ADJUSTMENT_OUT`. The direction comes from the
    /// type; the amount is always positive.
    pub movement_type: String,
    pub amount: f64,
    pub reason: String,
    pub notes: Option<String>,
}

pub(crate) fn create_manual_movement(conn: &Connection, current: &CurrentUser, input: CreateManualMovementInput) -> Result<CashMovement, AppError> {
    let movement_type = CashMovementType::parse(input.movement_type.trim()).map_err(AppError::Validation)?;
    if !movement_type.is_manual() {
        return Err(AppError::Validation("automatic movements cannot be created manually".to_string()));
    }
    if !input.amount.is_finite() || input.amount <= 0.0 {
        return Err(AppError::Validation("amount must be greater than zero".to_string()));
    }
    if input.amount > MAX_AMOUNT {
        return Err(AppError::Validation("amount is too large".to_string()));
    }
    let reason = input.reason.trim().to_string();
    if reason.is_empty() {
        return Err(AppError::Validation("reason is required".to_string()));
    }
    check_max_length("reason", &reason, MAX_REASON_LENGTH)?;
    let notes = normalize_optional(&input.notes);
    if let Some(value) = &notes {
        check_max_length("notes", value, MAX_NOTES_LENGTH)?;
    }
    let amount = round_money(input.amount);

    let tx = conn.unchecked_transaction()?;
    let session_id = cash_repository::find_open_session_id(&tx)?.ok_or_else(|| AppError::Validation("no cash session is currently open".to_string()))?;
    let name = user_name(&tx, current.id)?;
    let movement_id = cash_repository::insert_movement(
        &tx,
        &NewMovement {
            session_id,
            movement_type,
            amount,
            financial_transaction_id: None,
            reason: Some(&reason),
            notes: notes.as_deref(),
            user_id: current.id,
            user_name: &name,
        },
    )?
    .ok_or_else(|| AppError::Database("the movement could not be recorded".to_string()))?;
    audit_service::record_event(
        &tx,
        current,
        AuditAction::Create,
        AuditModule::Finance,
        Some(AUDIT_MOVEMENT),
        Some(movement_id),
        Some(reason.clone()),
        Some(format!("Mouvement de caisse {} · Montant: {} · Caisse n°{session_id}", movement_type.as_str(), format_amount(amount))),
    )?;
    tx.commit()?;
    cash_repository::get_movement(conn, movement_id)?.ok_or_else(|| AppError::Database("the movement could not be read back".to_string()))
}

pub(crate) fn cancel_movement(conn: &Connection, current: &CurrentUser, movement_id: i64, reason: Option<String>) -> Result<CashMovement, AppError> {
    let reason = normalize_optional(&reason);
    if let Some(value) = &reason {
        check_max_length("reason", value, MAX_REASON_LENGTH)?;
    }

    let tx = conn.unchecked_transaction()?;
    let movement = cash_repository::get_movement_ref(&tx, movement_id)?.ok_or_else(|| AppError::NotFound(format!("cash movement {movement_id} not found")))?;
    if !movement.movement_type.is_manual() {
        return Err(AppError::Validation("an automatic movement follows its source transaction and cannot be cancelled here".to_string()));
    }
    if movement.session_status != CashSessionStatus::Open {
        return Err(AppError::Validation("a movement of a closed cash session cannot be modified".to_string()));
    }
    if movement.status != CashMovementStatus::Active {
        return Err(AppError::Validation("this movement is already cancelled".to_string()));
    }
    let name = user_name(&tx, current.id)?;
    if !cash_repository::cancel_movement(&tx, movement_id, current.id, &name, reason.as_deref())? {
        return Err(AppError::Validation("this movement is already cancelled".to_string()));
    }
    audit_service::record_event(
        &tx,
        current,
        AuditAction::Update,
        AuditModule::Finance,
        Some(AUDIT_MOVEMENT),
        Some(movement_id),
        Some(format!("Mouvement n°{movement_id}")),
        Some(format!("Mouvement annulé · {} · Montant: {} · Caisse n°{}", movement.movement_type.as_str(), format_amount(movement.amount), movement.session_id)),
    )?;
    tx.commit()?;
    cash_repository::get_movement(conn, movement_id)?.ok_or_else(|| AppError::Database("the movement could not be read back".to_string()))
}

// --- Automatic movements from the ledger ---

/// Reconciles the cash effect of one ledger row. Idempotent: called after
/// a payment or charge is created, edited or cancelled, it converges on
/// the same result however many times it runs.
///
/// - Eligible (ACTIVE, paid in `CASH`) and no movement yet: linked to the
///   OPEN session if there is one; otherwise nothing is created (the row
///   is reported by `list_unassigned`).
/// - Already linked to an OPEN session: kept in step (amount changed,
///   cancelled, or no longer cash).
/// - Linked to a CLOSED session: left exactly as it was. The physical
///   cash really moved in that session; a later edit or cancellation of
///   the source never rewrites a closed statement (the correction, if
///   any, is a manual movement in the current session).
pub(crate) fn sync_transaction_cash_effect(conn: &Connection, current: &CurrentUser, transaction_id: i64) -> Result<(), AppError> {
    let info = cash_repository::get_transaction_cash_info(conn, transaction_id)?
        .ok_or_else(|| AppError::NotFound(format!("transaction {transaction_id} not found")))?;
    let eligible = info.is_active && info.payment_method == Some(PaymentMethod::Cash) && info.amount > 0.0;

    match cash_repository::find_movement_by_transaction(conn, transaction_id)? {
        Some(existing) => {
            if existing.session_status == CashSessionStatus::Closed {
                return Ok(());
            }
            if eligible {
                if existing.status == CashMovementStatus::Cancelled || (existing.amount - info.amount).abs() > 1e-9 {
                    cash_repository::update_linked_movement(conn, existing.id, info.amount, CashMovementStatus::Active, None)?;
                }
            } else if existing.status == CashMovementStatus::Active {
                cash_repository::update_linked_movement(conn, existing.id, existing.amount, CashMovementStatus::Cancelled, Some("source transaction cancelled or no longer paid in cash"))?;
            }
        }
        None => {
            if !eligible {
                return Ok(());
            }
            let Some(session_id) = cash_repository::find_open_session_id(conn)? else {
                return Ok(());
            };
            let name = user_name(conn, current.id)?;
            let movement_type = match info.transaction_type {
                TransactionType::Revenue => CashMovementType::PaymentCashIn,
                TransactionType::Expense => CashMovementType::ExpenseCashOut,
            };
            cash_repository::insert_movement(
                conn,
                &NewMovement {
                    session_id,
                    movement_type,
                    amount: info.amount,
                    financial_transaction_id: Some(transaction_id),
                    reason: None,
                    notes: None,
                    user_id: current.id,
                    user_name: &name,
                },
            )?;
        }
    }
    Ok(())
}

/// Resyncs the cash effect of every payment recorded against one child
/// subscription. Needed on the assignment / renewal path, whose payment
/// registration returns the subscription (not the transaction id): the
/// initial payment taken there is a normal ledger row and must reach the
/// register exactly like one taken through "Compléter le paiement".
/// Idempotent — rows already linked are left alone (the unique
/// `financial_transaction_id` index is the real guard), so a repeated
/// call can never double-count.
pub(crate) fn sync_subscription_payments_cash_effect(conn: &Connection, current: &CurrentUser, child_subscription_id: i64) -> Result<(), AppError> {
    for transaction_id in cash_repository::list_subscription_transaction_ids(conn, child_subscription_id)? {
        sync_transaction_cash_effect(conn, current, transaction_id)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{self, AuthState};
    use crate::models::permission::{Module, ModulePermission};
    use crate::models::user::UserRole;
    use crate::repositories::user_repository::NewUser;
    use crate::repositories::{financial_report_repository, user_permission_repository};
    use crate::services::audit_service::ListAuditLogsInput;
    use crate::services::expense_service::{self, ExpenseInput};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_user(conn: &Connection, username: &str, full_name: &str, role: UserRole) -> CurrentUser {
        let id = user_repository::create_user(conn, &NewUser { full_name: full_name.to_string(), username: username.to_string(), password_hash: "hash".to_string(), role })
            .unwrap()
            .id;
        CurrentUser { id, role }
    }

    fn admin(conn: &Connection) -> CurrentUser {
        create_user(conn, "admin", "Amel Haddad", UserRole::Admin)
    }

    fn open(conn: &Connection, user: &CurrentUser, amount: f64) -> CashSession {
        open_session(conn, user, OpenCashSessionInput { opening_amount: amount, notes: None }).unwrap()
    }

    fn manual(conn: &Connection, user: &CurrentUser, kind: &str, amount: f64) -> Result<CashMovement, AppError> {
        create_manual_movement(conn, user, CreateManualMovementInput { movement_type: kind.to_string(), amount, reason: "Motif".to_string(), notes: None })
    }

    /// A raw ledger row, the way the existing tests build fixtures.
    fn ledger_row(conn: &Connection, kind: &str, amount: f64, method: Option<&str>, date: &str) -> i64 {
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, payment_method, created_at, updated_at)
             VALUES (?1, 3, ?2, ?3, 'OTHER', ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            rusqlite::params![kind, amount, date, method],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn expense(conn: &Connection, amount: f64, method: Option<&str>) -> i64 {
        expense_service::create_expense(
            conn,
            ExpenseInput {
                category_id: 6,
                expense_date: "2026-03-01".to_string(),
                amount,
                label: "Loyer".to_string(),
                supplier: None,
                invoice_number: None,
                notes: None,
                payment_method: method.map(str::to_string),
            },
        )
        .unwrap()
        .id
    }

    fn revenue_summary(conn: &Connection) -> crate::models::financial_report::FinancialReportSummary {
        financial_report_repository::get_financial_report_summary(conn, &financial_report_repository::FinancialReportFilter::default()).unwrap()
    }

    // --- opening ---

    #[test]
    fn opens_the_first_session_with_user_time_and_amount() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open_session(&conn, &user, OpenCashSessionInput { opening_amount: 5000.0, notes: Some(" Matin ".to_string()) }).unwrap();
        assert_eq!(session.status, CashSessionStatus::Open);
        assert_eq!(session.opening_amount, 5000.0);
        assert_eq!(session.opened_by_name, "Amel Haddad");
        assert!(!session.opened_at.is_empty());
        assert_eq!(session.opening_notes.as_deref(), Some("Matin"));
        assert_eq!(session.theoretical_balance, 5000.0);
        assert_eq!(get_current_session(&conn).unwrap().unwrap().id, session.id);
    }

    #[test]
    fn a_zero_opening_amount_is_allowed_and_a_negative_one_is_not() {
        let conn = setup_db();
        let user = admin(&conn);
        assert!(open_session(&conn, &user, OpenCashSessionInput { opening_amount: -1.0, notes: None }).is_err());
        assert!(open_session(&conn, &user, OpenCashSessionInput { opening_amount: f64::NAN, notes: None }).is_err());
        assert_eq!(open(&conn, &user, 0.0).theoretical_balance, 0.0);
    }

    #[test]
    fn a_second_open_session_is_rejected_and_nothing_is_auto_closed() {
        let conn = setup_db();
        let user = admin(&conn);
        let first = open(&conn, &user, 100.0);
        let second = open_session(&conn, &user, OpenCashSessionInput { opening_amount: 200.0, notes: None });
        assert!(matches!(second, Err(AppError::Validation(message)) if message.contains("already open")));
        assert_eq!(get_session(&conn, first.id).unwrap().status, CashSessionStatus::Open, "the existing session is left alone");
    }

    #[test]
    fn the_database_itself_refuses_two_open_sessions() {
        let conn = setup_db();
        let user = admin(&conn);
        open(&conn, &user, 100.0);
        let direct = conn.execute(
            "INSERT INTO cash_sessions (status, opened_at, opened_by_user_id, opened_by_name, opening_amount, created_at, updated_at)
             VALUES ('OPEN', 'x', ?1, 'x', 0, 'x', 'x')",
            [user.id],
        );
        assert!(direct.is_err(), "the partial unique index is the real guarantee, not just the service check");
    }

    #[test]
    fn the_opening_fund_is_not_revenue_or_expense() {
        let conn = setup_db();
        let user = admin(&conn);
        open(&conn, &user, 50000.0);
        let summary = revenue_summary(&conn);
        assert_eq!((summary.total_revenue, summary.total_expenses, summary.net_balance), (0.0, 0.0, 0.0));
        let ledger_rows: i64 = conn.query_row("SELECT COUNT(*) FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(ledger_rows, 0, "opening a session writes nothing to the ledger");
    }

    // --- automatic movements ---

    #[test]
    fn a_cash_payment_increases_the_register_and_a_bank_transfer_does_not() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let cash = ledger_row(&conn, "REVENUE", 300.0, Some("CASH"), "2026-03-01");
        let bank = ledger_row(&conn, "REVENUE", 900.0, Some("BANK_TRANSFER"), "2026-03-01");
        let card = ledger_row(&conn, "REVENUE", 700.0, Some("CARD"), "2026-03-01");
        let unspecified = ledger_row(&conn, "REVENUE", 500.0, None, "2026-03-01");
        for id in [cash, bank, card, unspecified] {
            sync_transaction_cash_effect(&conn, &user, id).unwrap();
        }
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.payments_in_total, 300.0);
        assert_eq!(after.theoretical_balance, 1300.0);
        assert_eq!(after.movement_count, 1);
    }

    #[test]
    fn a_cash_expense_decreases_the_register_and_a_non_cash_one_does_not() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let cash = expense(&conn, 250.0, Some("CASH"));
        let bank = expense(&conn, 800.0, Some("BANK_TRANSFER"));
        let none = expense(&conn, 100.0, None);
        for id in [cash, bank, none] {
            sync_transaction_cash_effect(&conn, &user, id).unwrap();
        }
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.expenses_out_total, 250.0);
        assert_eq!(after.theoretical_balance, 750.0);
    }

    #[test]
    fn syncing_the_same_transaction_twice_never_duplicates_the_cash_effect() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 0.0);
        let id = ledger_row(&conn, "REVENUE", 400.0, Some("CASH"), "2026-03-01");
        for _ in 0..3 {
            sync_transaction_cash_effect(&conn, &user, id).unwrap();
        }
        assert_eq!(get_session(&conn, session.id).unwrap().cash_in_total, 400.0);
        let direct = conn.execute(
            "INSERT INTO cash_movements (session_id, movement_type, direction, amount, financial_transaction_id, status, occurred_at, created_by_user_id, created_by_name, created_at, updated_at)
             VALUES (?1, 'PAYMENT_CASH_IN', 'IN', 400, ?2, 'ACTIVE', 'x', ?3, 'x', 'x', 'x')",
            rusqlite::params![session.id, id, user.id],
        );
        assert!(direct.is_err(), "the unique index is the real duplicate guard");
    }

    #[test]
    fn a_cash_transaction_with_no_open_session_is_reported_not_silently_attached() {
        let conn = setup_db();
        let user = admin(&conn);
        let first = open(&conn, &user, 0.0);
        close_session(&conn, &user, CloseCashSessionInput { session_id: first.id, counted_amount: 0.0, notes: None }).unwrap();

        let orphan = ledger_row(&conn, "REVENUE", 150.0, Some("CASH"), "2026-03-02");
        sync_transaction_cash_effect(&conn, &user, orphan).unwrap();

        let unassigned = list_unassigned(&conn).unwrap();
        assert_eq!(unassigned.count, 1);
        assert_eq!(unassigned.items[0].transaction_id, orphan);
        assert_eq!(unassigned.items[0].amount, 150.0);
        assert_eq!(get_session(&conn, first.id).unwrap().cash_in_total, 0.0, "the closed session is untouched");
        let second = open(&conn, &user, 0.0);
        assert_eq!(get_session(&conn, second.id).unwrap().cash_in_total, 0.0, "and it is not attached retroactively either");
    }

    #[test]
    fn cash_rows_that_predate_the_register_are_not_reported_as_unassigned() {
        let conn = setup_db();
        let user = admin(&conn);
        ledger_row(&conn, "REVENUE", 150.0, Some("CASH"), "2025-01-02");
        assert_eq!(list_unassigned(&conn).unwrap().count, 0, "no session was ever opened: nothing is expected to be linked");
        open(&conn, &user, 0.0);
        assert_eq!(list_unassigned(&conn).unwrap().count, 0, "a row created before the first session is history, not a gap");
    }

    // --- manual movements ---

    #[test]
    fn manual_movements_have_their_direction_from_the_type() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        assert_eq!(manual(&conn, &user, "MANUAL_CASH_IN", 100.0).unwrap().direction, crate::models::cash::CashDirection::In);
        assert_eq!(manual(&conn, &user, "MANUAL_CASH_OUT", 30.0).unwrap().direction, crate::models::cash::CashDirection::Out);
        manual(&conn, &user, "DEPOSIT", 200.0).unwrap();
        manual(&conn, &user, "WITHDRAWAL", 500.0).unwrap();
        manual(&conn, &user, "ADJUSTMENT_IN", 5.0).unwrap();
        manual(&conn, &user, "ADJUSTMENT_OUT", 2.0).unwrap();
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.manual_in_total, 305.0);
        assert_eq!(after.manual_out_total, 532.0);
        assert_eq!(after.theoretical_balance, 773.0);
    }

    #[test]
    fn manual_movements_reject_bad_amounts_types_and_missing_reason() {
        let conn = setup_db();
        let user = admin(&conn);
        open(&conn, &user, 0.0);
        for amount in [0.0, -5.0, f64::NAN] {
            assert!(matches!(manual(&conn, &user, "MANUAL_CASH_IN", amount), Err(AppError::Validation(_))), "amount {amount}");
        }
        assert!(manual(&conn, &user, "PAYMENT_CASH_IN", 10.0).is_err(), "automatic types cannot be created by hand");
        assert!(manual(&conn, &user, "EXPENSE_CASH_OUT", 10.0).is_err());
        assert!(manual(&conn, &user, "BOGUS", 10.0).is_err());
        let no_reason = create_manual_movement(&conn, &user, CreateManualMovementInput { movement_type: "DEPOSIT".to_string(), amount: 10.0, reason: "  ".to_string(), notes: None });
        assert!(matches!(no_reason, Err(AppError::Validation(_))));
    }

    #[test]
    fn manual_movements_need_an_open_session() {
        let conn = setup_db();
        let user = admin(&conn);
        assert!(matches!(manual(&conn, &user, "DEPOSIT", 10.0), Err(AppError::Validation(message)) if message.contains("no cash session")));
        let session = open(&conn, &user, 0.0);
        close_session(&conn, &user, CloseCashSessionInput { session_id: session.id, counted_amount: 0.0, notes: None }).unwrap();
        assert!(manual(&conn, &user, "DEPOSIT", 10.0).is_err(), "nothing can be added once the session is closed");
    }

    #[test]
    fn manual_movements_never_touch_revenus_charges_or_resultat_net() {
        let conn = setup_db();
        let user = admin(&conn);
        open(&conn, &user, 1000.0);
        ledger_row(&conn, "REVENUE", 700.0, Some("CASH"), "2026-03-01");
        let before = revenue_summary(&conn);
        manual(&conn, &user, "WITHDRAWAL", 400.0).unwrap();
        manual(&conn, &user, "DEPOSIT", 90.0).unwrap();
        manual(&conn, &user, "MANUAL_CASH_OUT", 10.0).unwrap();
        let after = revenue_summary(&conn);
        assert_eq!((before.total_revenue, before.total_expenses, before.net_balance), (after.total_revenue, after.total_expenses, after.net_balance));
        let ledger_rows: i64 = conn.query_row("SELECT COUNT(*) FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(ledger_rows, 1);
    }

    #[test]
    fn a_cancelled_manual_movement_is_kept_but_leaves_the_balance() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let movement = manual(&conn, &user, "WITHDRAWAL", 400.0).unwrap();
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 600.0);

        let cancelled = cancel_movement(&conn, &user, movement.id, Some("Saisie erronée".to_string())).unwrap();

        assert_eq!(cancelled.status, CashMovementStatus::Cancelled);
        assert_eq!(cancelled.cancel_reason.as_deref(), Some("Saisie erronée"));
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.theoretical_balance, 1000.0);
        assert_eq!(after.movement_count, 1, "never deleted");
        let listed = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        assert_eq!(listed.total_items, 1);
        assert!(cancel_movement(&conn, &user, movement.id, None).is_err(), "cannot be cancelled twice");
    }

    #[test]
    fn an_automatic_movement_cannot_be_cancelled_by_hand() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 0.0);
        let id = ledger_row(&conn, "REVENUE", 100.0, Some("CASH"), "2026-03-01");
        sync_transaction_cash_effect(&conn, &user, id).unwrap();
        let listed = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        assert!(matches!(cancel_movement(&conn, &user, listed.items[0].id, None), Err(AppError::Validation(_))));
    }

    // --- balance ---

    #[test]
    fn the_theoretical_balance_is_fund_plus_inflows_minus_outflows() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 1000.0, "opening amount only");

        let revenue = ledger_row(&conn, "REVENUE", 500.0, Some("CASH"), "2026-03-01");
        sync_transaction_cash_effect(&conn, &user, revenue).unwrap();
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 1500.0);

        let charge = expense(&conn, 200.0, Some("CASH"));
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();
        manual(&conn, &user, "DEPOSIT", 50.0).unwrap();
        manual(&conn, &user, "WITHDRAWAL", 300.0).unwrap();
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.cash_in_total, 550.0);
        assert_eq!(after.cash_out_total, 500.0);
        assert_eq!(after.theoretical_balance, 1050.0);
    }

    #[test]
    fn money_sums_do_not_surface_floating_point_noise() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 0.1);
        manual(&conn, &user, "DEPOSIT", 0.2).unwrap();
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 0.3, "0.1 + 0.2 must read 0.3");
    }

    // --- closing ---

    fn close(conn: &Connection, user: &CurrentUser, id: i64, counted: f64) -> Result<CashSession, AppError> {
        close_session(conn, user, CloseCashSessionInput { session_id: id, counted_amount: counted, notes: Some("Fin de journée".to_string()) })
    }

    #[test]
    fn closing_stores_the_snapshot_user_and_time() {
        let conn = setup_db();
        let opener = admin(&conn);
        let closer = create_user(&conn, "closer", "Karim Benali", UserRole::Admin);
        let session = open(&conn, &opener, 1000.0);
        manual(&conn, &opener, "DEPOSIT", 200.0).unwrap();

        let closed = close(&conn, &closer, session.id, 1200.0).unwrap();

        assert_eq!(closed.status, CashSessionStatus::Closed);
        assert_eq!(closed.theoretical_balance, 1200.0);
        assert_eq!(closed.counted_amount, Some(1200.0));
        assert_eq!(closed.difference_amount, Some(0.0), "balanced");
        assert_eq!(closed.closed_by_name.as_deref(), Some("Karim Benali"));
        assert_eq!(closed.opened_by_name, "Amel Haddad");
        assert!(closed.closed_at.is_some());
        assert_eq!(closed.closing_notes.as_deref(), Some("Fin de journée"));
    }

    #[test]
    fn the_difference_is_signed_and_never_clamped() {
        let conn = setup_db();
        let user = admin(&conn);
        let over = open(&conn, &user, 1000.0);
        assert_eq!(close(&conn, &user, over.id, 1040.5).unwrap().difference_amount, Some(40.5), "excédent");
        let short = open(&conn, &user, 1000.0);
        assert_eq!(close(&conn, &user, short.id, 960.0).unwrap().difference_amount, Some(-40.0), "manque");
    }

    #[test]
    fn a_cash_difference_never_becomes_revenue_or_an_expense() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        close(&conn, &user, session.id, 400.0).unwrap();
        let summary = revenue_summary(&conn);
        assert_eq!((summary.total_revenue, summary.total_expenses), (0.0, 0.0));
        let ledger_rows: i64 = conn.query_row("SELECT COUNT(*) FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(ledger_rows, 0);
    }

    #[test]
    fn a_closed_session_cannot_be_closed_again_or_receive_movements() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 100.0);
        close(&conn, &user, session.id, 100.0).unwrap();
        assert!(matches!(close(&conn, &user, session.id, 999.0), Err(AppError::Validation(message)) if message.contains("already closed")));
        assert_eq!(get_session(&conn, session.id).unwrap().counted_amount, Some(100.0), "the first closure is never overwritten");
        assert!(close(&conn, &user, 9999, 1.0).is_err(), "unknown session");
        assert!(close_session(&conn, &user, CloseCashSessionInput { session_id: session.id, counted_amount: -1.0, notes: None }).is_err());
    }

    #[test]
    fn the_database_makes_a_closed_session_and_its_movements_immutable() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 100.0);
        let movement = manual(&conn, &user, "DEPOSIT", 10.0).unwrap();
        close(&conn, &user, session.id, 110.0).unwrap();

        assert!(conn.execute("UPDATE cash_sessions SET opening_amount = 999 WHERE id = ?1", [session.id]).is_err());
        assert!(conn.execute("UPDATE cash_sessions SET difference_amount = 0 WHERE id = ?1", [session.id]).is_err());
        assert!(conn.execute("UPDATE cash_movements SET amount = 999 WHERE id = ?1", [movement.id]).is_err());
        assert!(conn.execute("UPDATE cash_movements SET status = 'CANCELLED' WHERE id = ?1", [movement.id]).is_err());
        assert!(conn
            .execute(
                "INSERT INTO cash_movements (session_id, movement_type, direction, amount, status, occurred_at, created_by_user_id, created_by_name, created_at, updated_at)
                 VALUES (?1, 'DEPOSIT', 'IN', 5, 'ACTIVE', 'x', ?2, 'x', 'x', 'x')",
                rusqlite::params![session.id, user.id]
            )
            .is_err());
        let still = get_session(&conn, session.id).unwrap();
        assert_eq!((still.opening_amount, still.theoretical_balance), (100.0, 110.0));
        assert!(cancel_movement(&conn, &user, movement.id, None).is_err(), "and the service refuses first");
    }

    #[test]
    fn a_closed_session_is_not_rewritten_by_later_changes_to_its_source_transactions() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let charge = expense(&conn, 300.0, Some("CASH"));
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();
        let closed = close(&conn, &user, session.id, 700.0).unwrap();
        assert_eq!(closed.theoretical_balance, 700.0);

        // The charge is cancelled and edited after closing.
        expense_service::cancel_expense(&conn, charge).unwrap();
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();

        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.theoretical_balance, 700.0);
        assert_eq!(after.expenses_out_total, 300.0, "the cash really left in that session");
        assert_eq!((after.counted_amount, after.difference_amount), (Some(700.0), Some(0.0)));
        // …and the cancelled charge leaves Charges as usual.
        assert_eq!(revenue_summary(&conn).total_expenses, 0.0);
    }

    #[test]
    fn cancelling_a_cash_expense_in_an_open_session_updates_the_balance() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let charge = expense(&conn, 300.0, Some("CASH"));
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 700.0);

        expense_service::cancel_expense(&conn, charge).unwrap();
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();

        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.theoretical_balance, 1000.0);
        assert_eq!(after.movement_count, 1, "the movement is kept, marked cancelled");
        let listed = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        assert_eq!(listed.items[0].status, CashMovementStatus::Cancelled);
        assert_eq!(listed.items[0].reference.as_deref(), Some(&*format!("CHG-{charge:06}")));
    }

    #[test]
    fn editing_a_cash_expense_in_an_open_session_keeps_the_register_in_step() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 1000.0);
        let charge = expense(&conn, 300.0, Some("CASH"));
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();

        let update = |amount: f64, method: &str| {
            expense_service::update_expense(
                &conn,
                charge,
                ExpenseInput {
                    category_id: 6,
                    expense_date: "2026-03-01".to_string(),
                    amount,
                    label: "Loyer".to_string(),
                    supplier: None,
                    invoice_number: None,
                    notes: None,
                    payment_method: Some(method.to_string()),
                },
            )
            .unwrap();
            sync_transaction_cash_effect(&conn, &user, charge).unwrap();
        };
        update(450.0, "CASH");
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 550.0);
        update(450.0, "BANK_TRANSFER");
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 1000.0, "no longer paid in cash");
    }

    // --- history ---

    #[test]
    fn lists_sessions_with_pagination_sorting_and_filters() {
        let conn = setup_db();
        let user = admin(&conn);
        for amount in [100.0, 200.0, 300.0] {
            let session = open(&conn, &user, amount);
            if amount < 300.0 {
                close(&conn, &user, session.id, amount).unwrap();
            }
        }
        let all = list_sessions(&conn, ListCashSessionsInput::default()).unwrap();
        assert_eq!(all.total_items, 3);
        assert_eq!(all.items[0].opening_amount, 300.0, "newest first by default");

        let closed = list_sessions(&conn, ListCashSessionsInput { status: Some("CLOSED".to_string()), ..Default::default() }).unwrap();
        assert_eq!(closed.total_items, 2);
        let open_only = list_sessions(&conn, ListCashSessionsInput { status: Some("OPEN".to_string()), ..Default::default() }).unwrap();
        assert_eq!(open_only.total_items, 1);

        let by_amount = list_sessions(&conn, ListCashSessionsInput { sort_by: Some("opening_amount".to_string()), sort_direction: Some("ASC".to_string()), ..Default::default() }).unwrap();
        assert_eq!(by_amount.items[0].opening_amount, 100.0);

        let page_two = list_sessions(&conn, ListCashSessionsInput { page: Some(2), page_size: Some(2), ..Default::default() }).unwrap();
        assert_eq!((page_two.items.len(), page_two.total_items), (1, 3));

        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();
        let in_range = list_sessions(&conn, ListCashSessionsInput { date_from: Some(today.clone()), date_to: Some(today), ..Default::default() }).unwrap();
        assert_eq!(in_range.total_items, 3);
        let out_of_range = list_sessions(&conn, ListCashSessionsInput { date_from: Some("2000-01-01".to_string()), date_to: Some("2000-01-31".to_string()), ..Default::default() }).unwrap();
        assert_eq!(out_of_range.total_items, 0);
        assert!(list_sessions(&conn, ListCashSessionsInput { sort_by: Some("id; DROP TABLE cash_sessions".to_string()), ..Default::default() }).is_err());
        assert!(list_sessions(&conn, ListCashSessionsInput { status: Some("BOGUS".to_string()), ..Default::default() }).is_err());
    }

    #[test]
    fn a_closed_session_and_its_movements_stay_readable() {
        let conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 100.0);
        manual(&conn, &user, "DEPOSIT", 10.0).unwrap();
        let revenue = ledger_row(&conn, "REVENUE", 50.0, Some("CASH"), "2026-03-01");
        sync_transaction_cash_effect(&conn, &user, revenue).unwrap();
        close(&conn, &user, session.id, 160.0).unwrap();

        let fetched = get_session(&conn, session.id).unwrap();
        assert_eq!(fetched.status, CashSessionStatus::Closed);
        let movements = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        assert_eq!(movements.total_items, 2);
        assert!(movements.items.iter().any(|m| m.reference.as_deref() == Some(&*format!("PAI-{revenue:06}"))));
        assert!(movements.items.iter().any(|m| m.description.as_deref() == Some("Motif")));
        assert!(get_session(&conn, 9999).is_err());
        assert!(list_movements(&conn, ListCashMovementsInput { session_id: 9999, page: None, page_size: None }).is_err());
    }

    // --- RBAC ---

    #[test]
    fn finance_view_cannot_mutate_but_finance_manage_can() {
        let conn = setup_db();
        let auth = AuthState::new();
        let viewer = create_user(&conn, "viewer", "Viewer", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, viewer.id, &[ModulePermission { module: Module::Finance, can_view: true, can_manage: false }]).unwrap();
        auth.set_current_user(Some(viewer.id));
        assert!(auth::require_view(&auth, &conn, Module::Finance).is_ok());
        assert!(matches!(auth::require_manage(&auth, &conn, Module::Finance), Err(AppError::Forbidden(_))));

        let manager = create_user(&conn, "manager", "Manager", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, manager.id, &[ModulePermission { module: Module::Finance, can_view: true, can_manage: true }]).unwrap();
        auth.set_current_user(Some(manager.id));
        let allowed = auth::require_manage(&auth, &conn, Module::Finance).unwrap();
        assert_eq!(open(&conn, &allowed, 10.0).opened_by_name, "Manager");
    }

    // --- audit ---

    #[test]
    fn open_close_and_movement_mutations_are_audited_and_reads_are_not() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user = admin(&conn);
        auth.set_current_user(Some(user.id));

        let session = open(&conn, &user, 1000.0);
        let movement = manual(&conn, &user, "WITHDRAWAL", 200.0).unwrap();
        cancel_movement(&conn, &user, movement.id, None).unwrap();
        close(&conn, &user, session.id, 1000.0).unwrap();

        // Reads and rejected mutations leave no trace.
        let _ = get_current_session(&conn).unwrap();
        let _ = get_session(&conn, session.id).unwrap();
        let _ = list_sessions(&conn, ListCashSessionsInput::default()).unwrap();
        let _ = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        let _ = list_unassigned(&conn).unwrap();
        assert!(manual(&conn, &user, "DEPOSIT", 1.0).is_err());
        assert!(close(&conn, &user, session.id, 5.0).is_err());

        let logs = audit_service::list_audit_logs(&conn, &auth, ListAuditLogsInput { module: Some("FINANCE".to_string()), page_size: Some(100), ..Default::default() }).unwrap();
        assert_eq!(logs.total_items, 4, "open, movement created, movement cancelled, close — nothing else");
        let details: Vec<String> = logs.items.iter().filter_map(|log| log.details.clone()).collect();
        assert!(details.iter().any(|d| d.contains("Ouverture de caisse") && d.contains("1000.00")));
        assert!(details.iter().any(|d| d.contains("Clôture de caisse") && d.contains("Écart: 0.00")));
        assert!(details.iter().any(|d| d.contains("WITHDRAWAL") && d.contains("200.00")));
        assert!(details.iter().any(|d| d.contains("Mouvement annulé")));
        assert!(logs.items.iter().all(|log| log.username_snapshot == "admin"));
    }

    #[test]
    fn a_failed_mutation_leaves_no_partial_state_or_audit_row() {
        let conn = setup_db();
        let user = admin(&conn);
        open(&conn, &user, 10.0);
        let audit_before: i64 = conn.query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0)).unwrap();
        assert!(open_session(&conn, &user, OpenCashSessionInput { opening_amount: 5.0, notes: None }).is_err());
        let audit_after: i64 = conn.query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0)).unwrap();
        let sessions: i64 = conn.query_row("SELECT COUNT(*) FROM cash_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!((audit_before, sessions), (audit_after, 1));
    }

    // --- the real payment path ---

    #[test]
    fn a_real_cash_subscription_payment_moves_the_register_but_a_transfer_does_not() {
        use crate::models::child::{ChildStatus, Gender};
        use crate::models::child_subscription::{ChildSubscriptionStatus, PaymentStatus};
        use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
        use crate::repositories::child_repository::{self, NewChild};
        use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
        use crate::repositories::financial_transaction_repository::{self, RegisterSubscriptionPaymentInput};
        use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

        let mut conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 0.0);

        let mut make_child = |last: &str| {
            child_repository::insert_child(
                &mut conn,
                &NewChild {
                    first_name: "Ahmed".to_string(),
                    last_name: last.to_string(),
                    date_of_birth: "2020-01-01".to_string(),
                    gender: Gender::Male,
                    place_of_birth: None,
                    enrollment_date: "2026-01-01".to_string(),
                    group_name: None,
                    status: ChildStatus::Active,
                    notes: None,
                    primary_phone: None,
                    allergies: None,
                    medical_notes: None,
                    class_id: None,
                },
            )
            .unwrap()
            .id
        };
        let child_a = make_child("Alpha");
        let child_b = make_child("Beta");
        let plan_id = subscription_plan_repository::create_subscription_plan(
            &conn,
            &NewSubscriptionPlan {
                title: "Mensuel".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 10000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id;
        let subscribe = |child_id: i64| {
            child_subscription_repository::create_child_subscription(
                &conn,
                &NewChildSubscription {
                    child_id,
                    subscription_id: plan_id,
                    start_date: "2026-09-01".to_string(),
                    end_date: "2026-09-30".to_string(),
                    amount_paid: Some(10000.0),
                    status: ChildSubscriptionStatus::Active,
                },
            )
            .unwrap()
            .id
        };
        let sub_a = subscribe(child_a);
        let sub_b = subscribe(child_b);

        let mut pay = |sub: i64, method: PaymentMethod| {
            let (_, transaction) = financial_transaction_repository::record_subscription_payment(
                &mut conn,
                &RegisterSubscriptionPaymentInput {
                    child_subscription_id: sub,
                    amount: 4000.0,
                    entry_date: "2026-09-05".to_string(),
                    payment_method: Some(method),
                    notes: None,
                    new_paid_amount: 4000.0,
                    new_remaining_amount: 6000.0,
                    new_payment_status: PaymentStatus::Partial,
                },
            )
            .unwrap();
            transaction.id
        };
        let cash_payment = pay(sub_a, PaymentMethod::Cash);
        let transfer_payment = pay(sub_b, PaymentMethod::BankTransfer);
        sync_transaction_cash_effect(&conn, &user, cash_payment).unwrap();
        sync_transaction_cash_effect(&conn, &user, transfer_payment).unwrap();

        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.payments_in_total, 4000.0);
        let movements = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
        assert_eq!(movements.total_items, 1);
        assert_eq!(movements.items[0].description.as_deref(), Some("Paiement abonnement — Ahmed Alpha"));
        // Child B's subscription and the revenue ledger are untouched by the register.
        let sub_b_paid: f64 = conn.query_row("SELECT paid_amount FROM child_subscriptions WHERE id = ?1", [sub_b], |row| row.get(0)).unwrap();
        assert_eq!(sub_b_paid, 4000.0);
        assert_eq!(revenue_summary(&conn).total_revenue, 8000.0, "revenue counts both payments; the register only the cash one");
    }

    // --- Regression: payments taken while assigning / renewing a subscription ---
    //
    // The defect: `assign_subscription_to_child` recorded its initial
    // payment with no payment method (so it could never be CASH) and its
    // command never resynced the cash register. These tests drive the
    // exact service functions the assign command calls, in its order.

    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscription;
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};
    use crate::services::child_subscription_service::{self, AssignSubscriptionInput};
    use crate::services::financial_transaction_service::{self, RegisterSubscriptionPaymentApiInput};

    fn new_child(conn: &mut Connection, last_name: &str) -> i64 {
        child_repository::insert_child(
            conn,
            &NewChild {
                first_name: "Ahmed".to_string(),
                last_name: last_name.to_string(),
                date_of_birth: "2020-01-01".to_string(),
                gender: Gender::Male,
                place_of_birth: None,
                enrollment_date: "2026-01-01".to_string(),
                group_name: None,
                status: ChildStatus::Active,
                notes: None,
                primary_phone: None,
                allergies: None,
                medical_notes: None,
                class_id: None,
            },
        )
        .unwrap()
        .id
    }

    fn new_plan(conn: &Connection) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Mensuel".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 7000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id
    }

    /// What `assign_subscription_to_child_command` does: assign (which
    /// registers the initial payment), then resync the cash effect.
    #[allow(clippy::too_many_arguments)]
    fn assign_like_the_command(conn: &mut Connection, user: &CurrentUser, child_id: i64, plan_id: i64, start: &str, total: f64, paid_now: f64, method: Option<&str>) -> ChildSubscription {
        let subscription = child_subscription_service::assign_subscription_to_child(
            conn,
            AssignSubscriptionInput {
                child_id,
                subscription_id: plan_id,
                start_date: start.to_string(),
                amount_paid: Some(total),
                paid_now: Some(paid_now),
                payment_method: method.map(str::to_string),
            },
        )
        .unwrap();
        sync_subscription_payments_cash_effect(conn, user, subscription.id).unwrap();
        subscription
    }

    #[test]
    fn a_cash_payment_taken_when_registering_a_child_reaches_the_open_register() {
        for (amount, expected_balance) in [(7000.0, 10000.0), (9000.0, 12000.0)] {
            let mut conn = setup_db();
            let user = admin(&conn);
            let session = open(&conn, &user, 3000.0);
            let child_id = new_child(&mut conn, "Alpha");
            let plan_id = new_plan(&conn);

            let subscription = assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", amount, amount, Some("CASH"));

            assert_eq!(subscription.payment_status, Some(crate::models::child_subscription::PaymentStatus::Paid), "the payment itself is still saved");
            let ledger_method: String = conn.query_row("SELECT payment_method FROM financial_transactions WHERE source_id = ?1", [subscription.id], |row| row.get(0)).unwrap();
            assert_eq!(ledger_method, "CASH");
            let after = get_session(&conn, session.id).unwrap();
            assert_eq!(after.payments_in_total, amount);
            assert_eq!(after.cash_in_total, amount);
            assert_eq!(after.theoretical_balance, expected_balance);
            assert_eq!(after.movement_count, 1);
            let movements = list_movements(&conn, ListCashMovementsInput { session_id: session.id, page: None, page_size: None }).unwrap();
            assert_eq!(movements.items[0].session_id, session.id, "attached to the active register");
            assert_eq!(movements.items[0].description.as_deref(), Some("Paiement abonnement — Ahmed Alpha"));
            assert_eq!(movements.items[0].created_by_name, "Amel Haddad", "the responsible user is kept");
            assert_eq!(revenue_summary(&conn).total_revenue, amount, "revenue is unchanged by the register");
        }
    }

    #[test]
    fn a_cash_payment_taken_when_renewing_follows_the_same_rule_as_the_first_subscription() {
        let mut conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 3000.0);
        let child_id = new_child(&mut conn, "Alpha");
        let plan_id = new_plan(&conn);

        let first = assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 7000.0, Some("CASH"));
        let renewal = assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-10-01", 8000.0, 8000.0, Some("CASH"));

        assert!(!crate::repositories::child_subscription_repository::is_first_subscription_for_child(&conn, child_id, renewal.id).unwrap());
        assert_ne!(first.id, renewal.id);
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!(after.payments_in_total, 15000.0);
        assert_eq!(after.theoretical_balance, 18000.0);
        assert_eq!(after.movement_count, 2);
    }

    #[test]
    fn non_cash_and_unspecified_payments_taken_at_assignment_never_touch_the_register() {
        let mut conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 3000.0);
        let plan_id = new_plan(&conn);
        for (name, method) in [("Beta", Some("BANK_TRANSFER")), ("Gamma", Some("CARD")), ("Delta", Some("OTHER")), ("Epsilon", None)] {
            let child_id = new_child(&mut conn, name);
            assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 7000.0, method);
        }
        let after = get_session(&conn, session.id).unwrap();
        assert_eq!((after.movement_count, after.theoretical_balance), (0, 3000.0));
        assert_eq!(revenue_summary(&conn).total_revenue, 28000.0, "the four payments are still revenue");
    }

    #[test]
    fn a_cash_payment_taken_with_no_open_register_is_reported_not_attached() {
        let mut conn = setup_db();
        let user = admin(&conn);
        let earlier = open(&conn, &user, 100.0);
        close(&conn, &user, earlier.id, 100.0).unwrap();
        let child_id = new_child(&mut conn, "Alpha");
        let plan_id = new_plan(&conn);

        assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 7000.0, Some("CASH"));

        assert_eq!(get_session(&conn, earlier.id).unwrap().cash_in_total, 0.0, "the closed session is untouched");
        let unassigned = list_unassigned(&conn).unwrap();
        assert_eq!((unassigned.count, unassigned.items[0].amount), (1, 7000.0));
        let next = open(&conn, &user, 0.0);
        assert_eq!(get_session(&conn, next.id).unwrap().cash_in_total, 0.0, "and it is not attached retroactively either");
    }

    #[test]
    fn repeating_the_resync_or_completing_the_payment_never_double_counts() {
        let mut conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 0.0);
        let child_id = new_child(&mut conn, "Alpha");
        let plan_id = new_plan(&conn);

        let subscription = assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 3000.0, Some("CASH"));
        for _ in 0..3 {
            sync_subscription_payments_cash_effect(&conn, &user, subscription.id).unwrap();
        }
        assert_eq!(get_session(&conn, session.id).unwrap().payments_in_total, 3000.0, "repeated confirmation: one movement");

        // "Compléter le paiement" later: a second, distinct ledger row.
        let result = financial_transaction_service::register_subscription_payment(
            &mut conn,
            RegisterSubscriptionPaymentApiInput { child_subscription_id: subscription.id, amount: 4000.0, entry_date: "2026-09-05".to_string(), payment_method: Some("CASH".to_string()) },
        )
        .unwrap();
        sync_transaction_cash_effect(&conn, &user, result.transaction.id).unwrap();
        sync_subscription_payments_cash_effect(&conn, &user, subscription.id).unwrap();

        let after = get_session(&conn, session.id).unwrap();
        assert_eq!((after.payments_in_total, after.movement_count), (7000.0, 2));
    }

    #[test]
    fn an_invalid_payment_method_is_rejected_before_any_subscription_is_created() {
        let mut conn = setup_db();
        let child_id = new_child(&mut conn, "Alpha");
        let plan_id = new_plan(&conn);
        let result = child_subscription_service::assign_subscription_to_child(
            &mut conn,
            AssignSubscriptionInput {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-09-01".to_string(),
                amount_paid: Some(7000.0),
                paid_now: Some(7000.0),
                payment_method: Some("BITCOIN".to_string()),
            },
        );
        assert!(matches!(result, Err(AppError::Validation(_))));
        let subscriptions: i64 = conn.query_row("SELECT COUNT(*) FROM child_subscriptions", [], |row| row.get(0)).unwrap();
        assert_eq!(subscriptions, 0, "no orphan subscription");
    }

    #[test]
    fn the_assign_input_stays_backward_compatible_with_callers_that_send_no_payment_method() {
        let without: AssignSubscriptionInput = serde_json::from_str(r#"{"child_id":1,"subscription_id":2,"start_date":"2026-09-01","amount_paid":7000,"paid_now":7000}"#).unwrap();
        assert_eq!(without.payment_method, None);
        let with: AssignSubscriptionInput = serde_json::from_str(r#"{"child_id":1,"subscription_id":2,"start_date":"2026-09-01","payment_method":"CASH"}"#).unwrap();
        assert_eq!(with.payment_method.as_deref(), Some("CASH"));
    }

    #[test]
    fn closing_after_assignment_payments_balances_and_stays_stable() {
        let mut conn = setup_db();
        let user = admin(&conn);
        let session = open(&conn, &user, 3000.0);
        let child_id = new_child(&mut conn, "Alpha");
        let plan_id = new_plan(&conn);
        let subscription = assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 7000.0, Some("CASH"));
        let charge = expense(&conn, 500.0, Some("CASH"));
        sync_transaction_cash_effect(&conn, &user, charge).unwrap();
        manual(&conn, &user, "DEPOSIT", 100.0).unwrap();

        let closed = close(&conn, &user, session.id, 9600.0).unwrap();

        assert_eq!(closed.theoretical_balance, 9600.0);
        assert_eq!(closed.difference_amount, Some(0.0));
        sync_subscription_payments_cash_effect(&conn, &user, subscription.id).unwrap();
        assert_eq!(get_session(&conn, session.id).unwrap().theoretical_balance, 9600.0, "a closed session is not rewritten by a later resync");
    }

    #[test]
    fn the_payment_movement_and_totals_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("creche-cash-restart-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("creche.sqlite");

        let session_id = {
            let mut conn = Connection::open(&db_path).unwrap();
            crate::database::run_pending_migrations_for_tests(&mut conn).unwrap();
            let user = admin(&conn);
            let session = open(&conn, &user, 3000.0);
            let child_id = new_child(&mut conn, "Alpha");
            let plan_id = new_plan(&conn);
            assign_like_the_command(&mut conn, &user, child_id, plan_id, "2026-09-01", 7000.0, 7000.0, Some("CASH"));
            session.id
        };

        // "Restart": a brand-new connection to the same file, migrations re-run.
        let mut reopened = Connection::open(&db_path).unwrap();
        crate::database::run_pending_migrations_for_tests(&mut reopened).unwrap();
        let session = get_session(&reopened, session_id).unwrap();
        assert_eq!((session.payments_in_total, session.theoretical_balance, session.movement_count), (7000.0, 10000.0, 1));
        let movements = list_movements(&reopened, ListCashMovementsInput { session_id, page: None, page_size: None }).unwrap();
        assert_eq!(movements.items[0].reference.as_deref().map(|r| r.starts_with("PAI-")), Some(true));
        drop(reopened);
        std::fs::remove_dir_all(&dir).ok();
    }
}
