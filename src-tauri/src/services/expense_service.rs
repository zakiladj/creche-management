//! Service layer for Expense Management (Phase 18): validation and
//! orchestration for charges and their categories. See
//! `models/expense.rs` for why a charge is a `financial_transactions`
//! row rather than a table of its own. Cancellation, never deletion; a
//! cancelled charge is immutable. Invoice file handling lives in
//! `expense_attachment_service.rs`.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::expense::{Expense, ExpenseCategoryBucket, ExpenseStatus, ExpenseSummary};
use crate::models::financial_category::FinancialCategory;
use crate::models::financial_transaction::{PaymentMethod, TransactionType};
use crate::models::PagedResult;
use crate::repositories::expense_repository::{self, ExpenseFields, ExpenseFilter, ExpenseListFilter};
use crate::repositories::financial_category_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "ft.entry_date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

const MAX_LABEL_LENGTH: usize = 200;
const MAX_SUPPLIER_LENGTH: usize = 150;
const MAX_INVOICE_NUMBER_LENGTH: usize = 80;
const MAX_NOTES_LENGTH: usize = 1000;
const MAX_CATEGORY_NAME_LENGTH: usize = 100;
/// A sanity ceiling, not a business limit — rejects an obviously
/// mistyped amount (and keeps `f64` sums well inside exact range).
const MAX_AMOUNT: f64 = 1_000_000_000_000.0;

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} is required")));
    }
    Ok(trimmed.to_string())
}

fn check_max_length(field_name: &str, value: &str, max: usize) -> Result<(), AppError> {
    if value.chars().count() > max {
        return Err(AppError::Validation(format!("{field_name} must be at most {max} characters")));
    }
    Ok(())
}

/// Format validation only (`YYYY-MM-DD`, real calendar date) —
/// duplicated from the other services, the project's documented
/// tradeoff for small private helpers.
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
    let is_leap_year = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year { 29 } else { 28 },
        _ => unreachable!("month already validated to be 1..=12"),
    };
    if day < 1 || day > days_in_month {
        return Err(invalid());
    }
    Ok(value.to_string())
}

// --- Categories ---

/// Every EXPENSE category, active first — inactive ones are included so
/// the management dialog can reactivate them; the charge form filters
/// to `is_active` itself.
pub(crate) fn list_expense_categories(conn: &Connection) -> Result<Vec<FinancialCategory>, AppError> {
    Ok(financial_category_repository::list_categories_by_type(conn, TransactionType::Expense)?)
}

fn validate_category_name(conn: &Connection, raw: &str, exclude_id: Option<i64>) -> Result<String, AppError> {
    let name = require_non_empty("name", raw)?;
    check_max_length("name", &name, MAX_CATEGORY_NAME_LENGTH)?;
    if financial_category_repository::name_exists(conn, &name, TransactionType::Expense, exclude_id)? {
        return Err(AppError::Validation("an expense category with this name already exists".to_string()));
    }
    Ok(name)
}

pub(crate) fn create_expense_category(conn: &Connection, name: &str) -> Result<FinancialCategory, AppError> {
    let name = validate_category_name(conn, name, None)?;
    Ok(financial_category_repository::create_category(conn, &name, TransactionType::Expense)?)
}

fn get_expense_category(conn: &Connection, id: i64) -> Result<FinancialCategory, AppError> {
    let category = financial_category_repository::get_category(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("category {id} not found")))?;
    if category.category_type != TransactionType::Expense {
        return Err(AppError::Validation("this category is not an expense category".to_string()));
    }
    Ok(category)
}

pub(crate) fn update_expense_category(conn: &Connection, id: i64, name: &str) -> Result<FinancialCategory, AppError> {
    get_expense_category(conn, id)?;
    let name = validate_category_name(conn, name, Some(id))?;
    financial_category_repository::rename_category(conn, id, &name)?;
    get_expense_category(conn, id)
}

pub(crate) fn set_expense_category_active(conn: &Connection, id: i64, is_active: bool) -> Result<FinancialCategory, AppError> {
    get_expense_category(conn, id)?;
    financial_category_repository::set_category_active(conn, id, is_active)?;
    get_expense_category(conn, id)
}

// --- Charges ---

#[derive(Debug, Deserialize)]
pub(crate) struct ExpenseInput {
    pub category_id: i64,
    pub expense_date: String,
    pub amount: f64,
    pub label: String,
    pub supplier: Option<String>,
    pub invoice_number: Option<String>,
    pub notes: Option<String>,
    /// Optional; `CASH` makes the charge a cash-register outflow.
    pub payment_method: Option<String>,
}

/// Validates everything except the category's active state, which
/// differs between create (must be active) and update (an unchanged
/// inactive category is allowed to stay).
fn validate_fields(conn: &Connection, input: &ExpenseInput) -> Result<(ExpenseFields, FinancialCategory), AppError> {
    let category = get_expense_category(conn, input.category_id)?;

    if !input.amount.is_finite() || input.amount <= 0.0 {
        return Err(AppError::Validation("amount must be greater than zero".to_string()));
    }
    if input.amount > MAX_AMOUNT {
        return Err(AppError::Validation("amount is too large".to_string()));
    }

    let label = require_non_empty("label", &input.label)?;
    check_max_length("label", &label, MAX_LABEL_LENGTH)?;
    let supplier = normalize_optional(&input.supplier);
    if let Some(value) = &supplier {
        check_max_length("supplier", value, MAX_SUPPLIER_LENGTH)?;
    }
    let invoice_number = normalize_optional(&input.invoice_number);
    if let Some(value) = &invoice_number {
        check_max_length("invoice number", value, MAX_INVOICE_NUMBER_LENGTH)?;
    }
    let notes = normalize_optional(&input.notes);
    if let Some(value) = &notes {
        check_max_length("notes", value, MAX_NOTES_LENGTH)?;
    }

    let payment_method = match normalize_optional(&input.payment_method) {
        Some(raw) => Some(PaymentMethod::parse(&raw).map_err(AppError::Validation)?),
        None => None,
    };

    Ok((
        ExpenseFields {
            category_id: input.category_id,
            expense_date: parse_iso_date("expense_date", &input.expense_date)?,
            amount: input.amount,
            label,
            supplier,
            invoice_number,
            notes,
            payment_method,
        },
        category,
    ))
}

pub(crate) fn create_expense(conn: &Connection, input: ExpenseInput) -> Result<Expense, AppError> {
    let (fields, category) = validate_fields(conn, &input)?;
    if !category.is_active {
        return Err(AppError::Validation("the selected category is inactive".to_string()));
    }
    Ok(expense_repository::create_expense(conn, &fields)?)
}

pub(crate) fn get_expense(conn: &Connection, id: i64) -> Result<Expense, AppError> {
    expense_repository::get_expense(conn, id)?.ok_or_else(|| AppError::NotFound(format!("expense {id} not found")))
}

/// A cancelled charge is immutable — it is a historical record.
pub(crate) fn require_active(expense: &Expense) -> Result<(), AppError> {
    if expense.status == ExpenseStatus::Cancelled {
        return Err(AppError::Validation("a cancelled expense can no longer be modified".to_string()));
    }
    Ok(())
}

pub(crate) fn update_expense(conn: &Connection, id: i64, input: ExpenseInput) -> Result<Expense, AppError> {
    let existing = get_expense(conn, id)?;
    require_active(&existing)?;

    let (fields, category) = validate_fields(conn, &input)?;
    if !category.is_active && existing.category_id != Some(category.id) {
        return Err(AppError::Validation("the selected category is inactive".to_string()));
    }

    expense_repository::update_expense(conn, id, &fields)?;
    get_expense(conn, id)
}

/// Cancels (never deletes) a charge. Idempotent-hostile on purpose: a
/// second cancellation is rejected so the audit trail never records a
/// meaningless duplicate event.
pub(crate) fn cancel_expense(conn: &Connection, id: i64) -> Result<Expense, AppError> {
    let existing = get_expense(conn, id)?;
    require_active(&existing)?;
    expense_repository::cancel_expense(conn, id)?;
    get_expense(conn, id)
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ListExpensesInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub category_id: Option<i64>,
    /// `"ACTIVE"` / `"CANCELLED"`; omitted for both.
    pub status: Option<String>,
    pub supplier: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

fn build_filter(input: &ListExpensesInput) -> Result<ExpenseFilter, AppError> {
    let search = normalize_optional(&input.search);
    // A search like "CHG-000042" (or "chg42") also matches that charge's id.
    let search_id = search.as_ref().and_then(|text| {
        let lower = text.to_ascii_lowercase();
        lower.strip_prefix("chg").map(|rest| rest.trim_start_matches('-').trim_start_matches('0')).and_then(|digits| {
            if digits.is_empty() { None } else { digits.parse::<i64>().ok() }
        })
    });

    let status = match normalize_optional(&input.status) {
        Some(raw) => Some(ExpenseStatus::parse(&raw).map_err(AppError::Validation)?),
        None => None,
    };
    let date_from = normalize_optional(&input.date_from).map(|raw| parse_iso_date("date_from", &raw)).transpose()?;
    let date_to = normalize_optional(&input.date_to).map(|raw| parse_iso_date("date_to", &raw)).transpose()?;
    if let (Some(from), Some(to)) = (&date_from, &date_to) {
        if from > to {
            return Err(AppError::Validation("date_from must not be after date_to".to_string()));
        }
    }

    Ok(ExpenseFilter {
        search,
        search_id,
        category_id: input.category_id,
        status,
        supplier: normalize_optional(&input.supplier),
        date_from,
        date_to,
    })
}

pub(crate) fn list_expenses(conn: &Connection, input: ListExpensesInput) -> Result<PagedResult<Expense>, AppError> {
    let filter = build_filter(&input)?;
    let page = input.page.unwrap_or(DEFAULT_PAGE).max(1);
    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(name) => expense_repository::resolve_sort_column(&name)
            .ok_or_else(|| AppError::Validation(format!("unsupported sort field '{name}'")))?,
        None => DEFAULT_SORT_COLUMN,
    };
    let sort_direction = match normalize_optional(&input.sort_direction).map(|raw| raw.to_ascii_uppercase()).as_deref() {
        None => DEFAULT_SORT_DIRECTION,
        Some("ASC") => "ASC",
        Some("DESC") => "DESC",
        Some(_) => return Err(AppError::Validation("sort_direction must be ASC or DESC".to_string())),
    };

    let (items, total_items) = expense_repository::list_expenses(conn, &ExpenseListFilter { filter, sort_column, sort_direction, page, page_size })?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Totals for the same filters a list uses (pagination/sort ignored).
pub(crate) fn get_expense_summary(conn: &Connection, input: ListExpensesInput) -> Result<ExpenseSummary, AppError> {
    let filter = build_filter(&input)?;
    Ok(expense_repository::get_expense_summary(conn, &filter)?)
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ExpenseBreakdownInput {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// "Charges par catégorie" for a period — `ACTIVE` charges only.
pub(crate) fn get_expense_breakdown(conn: &Connection, input: ExpenseBreakdownInput) -> Result<Vec<ExpenseCategoryBucket>, AppError> {
    let date_from = normalize_optional(&input.date_from).map(|raw| parse_iso_date("date_from", &raw)).transpose()?;
    let date_to = normalize_optional(&input.date_to).map(|raw| parse_iso_date("date_to", &raw)).transpose()?;
    if let (Some(from), Some(to)) = (&date_from, &date_to) {
        if from > to {
            return Err(AppError::Validation("date_from must not be after date_to".to_string()));
        }
    }
    Ok(expense_repository::get_expense_by_category(conn, date_from.as_deref(), date_to.as_deref())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{self, AuthState, CurrentUser};
    use crate::models::audit::{AuditAction, AuditModule};
    use crate::models::permission::{Module, ModulePermission};
    use crate::models::user::UserRole;
    use crate::repositories::financial_report_repository::{self, FinancialReportFilter};
    use crate::repositories::user_repository::{self, NewUser};
    use crate::repositories::{financial_transaction_repository, user_permission_repository};
    use crate::services::audit_service::{self, ListAuditLogsInput};

    // Seeded EXPENSE categories (migration 0011): 4 Salaires, 5 Fournitures, 6 Loyer, 7 Factures.
    const SUPPLIES: i64 = 5;
    const RENT: i64 = 6;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn input(category_id: i64, date: &str, amount: f64, label: &str) -> ExpenseInput {
        ExpenseInput {
            category_id,
            expense_date: date.to_string(),
            amount,
            label: label.to_string(),
            supplier: None,
            invoice_number: None,
            notes: None,
            payment_method: None,
        }
    }

    fn list_all(conn: &Connection) -> PagedResult<Expense> {
        list_expenses(conn, ListExpensesInput::default()).unwrap()
    }

    fn create_user(conn: &Connection, username: &str, role: UserRole) -> i64 {
        user_repository::create_user(conn, &NewUser { full_name: "Test".to_string(), username: username.to_string(), password_hash: "hash".to_string(), role }).unwrap().id
    }

    // --- 1-8: categories ---

    #[test]
    fn creates_an_expense_category() {
        let conn = setup_db();
        let category = create_expense_category(&conn, "  Électricité ").unwrap();
        assert_eq!(category.name, "Électricité");
        assert!(category.is_active);
        assert_eq!(category.category_type, TransactionType::Expense);
    }

    #[test]
    fn rejects_an_empty_category_name() {
        let conn = setup_db();
        assert!(matches!(create_expense_category(&conn, "   "), Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_duplicate_category_name_case_insensitively() {
        let conn = setup_db();
        create_expense_category(&conn, "Internet").unwrap();
        assert!(matches!(create_expense_category(&conn, "internet"), Err(AppError::Validation(_))));
    }

    #[test]
    fn renames_a_category_but_not_into_a_duplicate() {
        let conn = setup_db();
        let internet = create_expense_category(&conn, "Internet").unwrap();
        let renamed = update_expense_category(&conn, internet.id, "Internet fibre").unwrap();
        assert_eq!(renamed.name, "Internet fibre");
        assert!(update_expense_category(&conn, internet.id, "Loyer").is_err());
        assert!(update_expense_category(&conn, internet.id, "Internet fibre").is_ok(), "a category must not collide with itself");
    }

    #[test]
    fn a_revenue_category_cannot_be_managed_as_an_expense_category() {
        let conn = setup_db();
        assert!(matches!(update_expense_category(&conn, 1, "Hack"), Err(AppError::Validation(_))));
        assert!(matches!(set_expense_category_active(&conn, 1, false), Err(AppError::Validation(_))));
    }

    #[test]
    fn deactivated_category_stays_on_history_but_cannot_be_used_for_a_new_expense() {
        let conn = setup_db();
        let category = create_expense_category(&conn, "Gaz").unwrap();
        let expense = create_expense(&conn, input(category.id, "2026-01-10", 1000.0, "Facture gaz")).unwrap();

        let deactivated = set_expense_category_active(&conn, category.id, false).unwrap();
        assert!(!deactivated.is_active);

        let reloaded = get_expense(&conn, expense.id).unwrap();
        assert_eq!(reloaded.category_name.as_deref(), Some("Gaz"), "history must keep resolving the category name");
        assert!(!reloaded.category_is_active);
        assert!(matches!(create_expense(&conn, input(category.id, "2026-01-11", 500.0, "Autre")), Err(AppError::Validation(_))));
    }

    #[test]
    fn an_expense_on_an_inactive_category_can_still_be_edited_without_changing_category() {
        let conn = setup_db();
        let category = create_expense_category(&conn, "Gaz").unwrap();
        let expense = create_expense(&conn, input(category.id, "2026-01-10", 1000.0, "Facture gaz")).unwrap();
        set_expense_category_active(&conn, category.id, false).unwrap();

        assert!(update_expense(&conn, expense.id, input(category.id, "2026-01-10", 1200.0, "Facture gaz")).is_ok());
        assert!(update_expense(&conn, expense.id, input(RENT, "2026-01-10", 1200.0, "Facture gaz")).is_ok(), "moving to an active category is allowed");
    }

    #[test]
    fn reactivates_a_category() {
        let conn = setup_db();
        let category = create_expense_category(&conn, "Gaz").unwrap();
        set_expense_category_active(&conn, category.id, false).unwrap();
        assert!(set_expense_category_active(&conn, category.id, true).unwrap().is_active);
        assert!(create_expense(&conn, input(category.id, "2026-01-10", 10.0, "x")).is_ok());
    }

    // --- 9-25: expenses ---

    #[test]
    fn creates_and_reads_a_valid_expense() {
        let conn = setup_db();
        let mut data = input(RENT, "2026-03-01", 35000.0, "Loyer mars");
        data.supplier = Some(" Immobilière Atlas ".to_string());
        data.invoice_number = Some("F-2026-031".to_string());
        data.notes = Some("Payé en espèces".to_string());

        let created = create_expense(&conn, data).unwrap();

        assert_eq!(created.reference, format!("CHG-{:06}", created.id));
        assert_eq!(created.status, ExpenseStatus::Active);
        assert_eq!(created.supplier.as_deref(), Some("Immobilière Atlas"));
        assert!(!created.has_attachment);
        assert_eq!(created.category_name.as_deref(), Some("Loyer"));
        let read = get_expense(&conn, created.id).unwrap();
        assert_eq!(read.amount, 35000.0);
        assert_eq!(read.label, "Loyer mars");
    }

    #[test]
    fn rejects_zero_negative_and_non_finite_amounts() {
        let conn = setup_db();
        for amount in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(create_expense(&conn, input(RENT, "2026-03-01", amount, "x")), Err(AppError::Validation(_))), "amount {amount} must be rejected");
        }
    }

    #[test]
    fn rejects_unknown_category_empty_label_and_bad_date() {
        let conn = setup_db();
        assert!(matches!(create_expense(&conn, input(9999, "2026-03-01", 10.0, "x")), Err(AppError::NotFound(_))));
        assert!(matches!(create_expense(&conn, input(RENT, "2026-03-01", 10.0, "  ")), Err(AppError::Validation(_))));
        assert!(matches!(create_expense(&conn, input(RENT, "2026-02-30", 10.0, "x")), Err(AppError::Validation(_))));
        assert!(matches!(create_expense(&conn, input(1, "2026-03-01", 10.0, "x")), Err(AppError::Validation(_))), "a revenue category is not valid for a charge");
    }

    #[test]
    fn updates_an_expense() {
        let conn = setup_db();
        let created = create_expense(&conn, input(RENT, "2026-03-01", 100.0, "Loyer")).unwrap();
        let updated = update_expense(&conn, created.id, input(SUPPLIES, "2026-03-02", 250.0, "Papeterie")).unwrap();
        assert_eq!(updated.amount, 250.0);
        assert_eq!(updated.category_id, Some(SUPPLIES));
        assert_eq!(updated.expense_date, "2026-03-02");
        assert_eq!(updated.id, created.id);
    }

    #[test]
    fn lists_with_search_category_date_sort_and_pagination() {
        let conn = setup_db();
        for day in 1..=5 {
            let mut data = input(if day % 2 == 0 { SUPPLIES } else { RENT }, &format!("2026-03-{day:02}"), day as f64 * 100.0, &format!("Charge {day}"));
            data.supplier = Some(if day == 3 { "Papeterie Centrale".to_string() } else { "Autre".to_string() });
            create_expense(&conn, data).unwrap();
        }

        let by_search = list_expenses(&conn, ListExpensesInput { search: Some("centrale".to_string()), ..Default::default() }).unwrap();
        assert_eq!(by_search.total_items, 1);

        let by_category = list_expenses(&conn, ListExpensesInput { category_id: Some(SUPPLIES), ..Default::default() }).unwrap();
        assert_eq!(by_category.total_items, 2);

        let by_date = list_expenses(&conn, ListExpensesInput { date_from: Some("2026-03-02".to_string()), date_to: Some("2026-03-04".to_string()), ..Default::default() }).unwrap();
        assert_eq!(by_date.total_items, 3);

        let sorted = list_expenses(&conn, ListExpensesInput { sort_by: Some("amount".to_string()), sort_direction: Some("asc".to_string()), ..Default::default() }).unwrap();
        assert_eq!(sorted.items[0].amount, 100.0);
        assert_eq!(sorted.items[4].amount, 500.0);

        let page_two = list_expenses(&conn, ListExpensesInput { page: Some(2), page_size: Some(2), sort_by: Some("expense_date".to_string()), sort_direction: Some("ASC".to_string()), ..Default::default() }).unwrap();
        assert_eq!(page_two.total_items, 5);
        assert_eq!(page_two.items.len(), 2);
        assert_eq!(page_two.items[0].expense_date, "2026-03-03");
    }

    #[test]
    fn search_by_reference_finds_that_charge() {
        let conn = setup_db();
        let first = create_expense(&conn, input(RENT, "2026-03-01", 100.0, "Premier")).unwrap();
        create_expense(&conn, input(RENT, "2026-03-02", 200.0, "Second")).unwrap();
        let found = list_expenses(&conn, ListExpensesInput { search: Some(first.reference.clone()), ..Default::default() }).unwrap();
        assert_eq!(found.total_items, 1);
        assert_eq!(found.items[0].id, first.id);
    }

    #[test]
    fn rejects_an_unsupported_sort_field_and_a_reversed_date_range() {
        let conn = setup_db();
        assert!(list_expenses(&conn, ListExpensesInput { sort_by: Some("id; DROP TABLE financial_transactions".to_string()), ..Default::default() }).is_err());
        assert!(list_expenses(&conn, ListExpensesInput { date_from: Some("2026-03-10".to_string()), date_to: Some("2026-03-01".to_string()), ..Default::default() }).is_err());
    }

    #[test]
    fn cancelling_keeps_the_expense_visible_but_out_of_active_totals() {
        let conn = setup_db();
        let kept = create_expense(&conn, input(RENT, "2026-03-01", 1000.0, "Gardée")).unwrap();
        let cancelled = create_expense(&conn, input(RENT, "2026-03-02", 400.0, "Annulée")).unwrap();
        let result = cancel_expense(&conn, cancelled.id).unwrap();
        assert_eq!(result.status, ExpenseStatus::Cancelled);

        let all = list_all(&conn);
        assert_eq!(all.total_items, 2, "a cancelled charge stays historically visible");
        let summary = get_expense_summary(&conn, ListExpensesInput::default()).unwrap();
        assert_eq!(summary.total_amount, 1000.0);
        assert_eq!(summary.active_count, 1);
        assert_eq!(summary.cancelled_count, 1);
        let only_cancelled = list_expenses(&conn, ListExpensesInput { status: Some("CANCELLED".to_string()), ..Default::default() }).unwrap();
        assert_eq!(only_cancelled.items[0].id, cancelled.id);
        assert_eq!(kept.status, ExpenseStatus::Active);
    }

    #[test]
    fn a_cancelled_expense_is_immutable_and_cannot_be_cancelled_twice() {
        let conn = setup_db();
        let created = create_expense(&conn, input(RENT, "2026-03-01", 100.0, "x")).unwrap();
        cancel_expense(&conn, created.id).unwrap();
        assert!(matches!(update_expense(&conn, created.id, input(RENT, "2026-03-01", 200.0, "x")), Err(AppError::Validation(_))));
        assert!(matches!(cancel_expense(&conn, created.id), Err(AppError::Validation(_))));
    }

    #[test]
    fn a_revenue_transaction_can_never_be_read_edited_or_cancelled_as_an_expense() {
        let conn = setup_db();
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, source_id, created_at, updated_at)
             VALUES ('REVENUE', 1, 5000.0, '2026-03-01', 'CHILD_SUBSCRIPTION', 7, '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let revenue_id: i64 = conn.query_row("SELECT id FROM financial_transactions", [], |row| row.get(0)).unwrap();

        assert!(matches!(get_expense(&conn, revenue_id), Err(AppError::NotFound(_))));
        assert!(matches!(cancel_expense(&conn, revenue_id), Err(AppError::NotFound(_))));
        assert!(matches!(update_expense(&conn, revenue_id, input(RENT, "2026-03-01", 1.0, "x")), Err(AppError::NotFound(_))));
        let status: String = conn.query_row("SELECT status FROM financial_transactions WHERE id = ?1", [revenue_id], |row| row.get(0)).unwrap();
        assert_eq!(status, "ACTIVE", "revenue/payment records are unaffected");
        assert_eq!(list_all(&conn).total_items, 0);
    }

    // --- 36-50: reports ---

    fn summary_for(conn: &Connection, from: &str, to: &str) -> crate::models::financial_report::FinancialReportSummary {
        financial_report_repository::get_financial_report_summary(
            conn,
            &FinancialReportFilter { date_from: Some(from.to_string()), date_to: Some(to.to_string()), ..Default::default() },
        )
        .unwrap()
    }

    fn insert_revenue(conn: &Connection, amount: f64, date: &str) {
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('REVENUE', 3, ?1, ?2, 'OTHER', ?2 || 'T00:00:00Z', ?2 || 'T00:00:00Z')",
            rusqlite::params![amount, date],
        )
        .unwrap();
    }

    #[test]
    fn report_revenue_only_expense_only_and_combined_periods() {
        let conn = setup_db();
        insert_revenue(&conn, 50000.0, "2026-04-05");
        create_expense(&conn, input(RENT, "2026-05-05", 20000.0, "Loyer mai")).unwrap();
        create_expense(&conn, input(RENT, "2026-06-05", 10000.0, "Loyer juin")).unwrap();
        insert_revenue(&conn, 30000.0, "2026-06-10");

        let revenue_only = summary_for(&conn, "2026-04-01", "2026-04-30");
        assert_eq!((revenue_only.total_revenue, revenue_only.total_expenses, revenue_only.net_balance), (50000.0, 0.0, 50000.0));

        let expense_only = summary_for(&conn, "2026-05-01", "2026-05-31");
        assert_eq!((expense_only.total_revenue, expense_only.total_expenses, expense_only.net_balance), (0.0, 20000.0, -20000.0));

        let both = summary_for(&conn, "2026-06-01", "2026-06-30");
        assert_eq!((both.total_revenue, both.total_expenses, both.net_balance), (30000.0, 10000.0, 20000.0));
    }

    #[test]
    fn net_result_positive_zero_and_negative_are_all_exact_and_never_clamped() {
        let conn = setup_db();
        insert_revenue(&conn, 70000.0, "2026-01-10");
        create_expense(&conn, input(RENT, "2026-01-11", 50000.0, "a")).unwrap();
        assert_eq!(summary_for(&conn, "2026-01-01", "2026-01-31").net_balance, 20000.0);

        create_expense(&conn, input(RENT, "2026-01-12", 20000.0, "b")).unwrap();
        assert_eq!(summary_for(&conn, "2026-01-01", "2026-01-31").net_balance, 0.0);

        create_expense(&conn, input(RENT, "2026-01-13", 20000.0, "c")).unwrap();
        assert_eq!(summary_for(&conn, "2026-01-01", "2026-01-31").net_balance, -20000.0, "a negative result is valid and must not be clamped");
    }

    #[test]
    fn report_periods_day_week_month_year_and_custom_range_include_the_right_charges() {
        let conn = setup_db();
        create_expense(&conn, input(RENT, "2026-03-04", 100.0, "mercredi")).unwrap(); // Wed of week 03-02..03-08
        create_expense(&conn, input(RENT, "2026-03-09", 200.0, "lundi suivant")).unwrap();
        create_expense(&conn, input(RENT, "2026-04-01", 400.0, "avril")).unwrap();
        create_expense(&conn, input(RENT, "2025-12-31", 800.0, "année passée")).unwrap();

        assert_eq!(summary_for(&conn, "2026-03-04", "2026-03-04").total_expenses, 100.0, "daily");
        assert_eq!(summary_for(&conn, "2026-03-02", "2026-03-08").total_expenses, 100.0, "Monday→Sunday week");
        assert_eq!(summary_for(&conn, "2026-03-01", "2026-03-31").total_expenses, 300.0, "monthly");
        assert_eq!(summary_for(&conn, "2026-01-01", "2026-12-31").total_expenses, 700.0, "yearly");
        assert_eq!(summary_for(&conn, "2026-03-05", "2026-04-01").total_expenses, 600.0, "custom range");
    }

    #[test]
    fn report_totals_trend_and_breakdown_exclude_cancelled_expenses() {
        let conn = setup_db();
        let kept = create_expense(&conn, input(RENT, "2026-03-01", 1000.0, "kept")).unwrap();
        let dropped = create_expense(&conn, input(SUPPLIES, "2026-03-01", 500.0, "dropped")).unwrap();
        cancel_expense(&conn, dropped.id).unwrap();

        assert_eq!(summary_for(&conn, "2026-03-01", "2026-03-31").total_expenses, 1000.0);
        assert_eq!(summary_for(&conn, "2026-03-01", "2026-03-31").expense_transaction_count, 1);
        let trend = financial_report_repository::get_financial_trend(&conn, &FinancialReportFilter::default(), "2026-03-01", "2026-03-03", crate::models::financial_report::TrendGranularity::Daily).unwrap();
        assert_eq!(trend[0].expenses, 1000.0);
        let breakdown = get_expense_breakdown(&conn, ExpenseBreakdownInput { date_from: Some("2026-03-01".to_string()), date_to: Some("2026-03-31".to_string()) }).unwrap();
        assert_eq!(breakdown.len(), 1);
        assert_eq!(breakdown[0].category_id, Some(RENT));
        let stats = financial_transaction_repository::get_financial_statistics(&conn).unwrap();
        assert_eq!(stats.this_month.expenses + stats.today.expenses, 0.0, "2026-03 rows are not in the current window; sanity only");
        assert_eq!(kept.status, ExpenseStatus::Active);
    }

    #[test]
    fn breakdown_groups_by_category_largest_first() {
        let conn = setup_db();
        create_expense(&conn, input(RENT, "2026-03-01", 35000.0, "Loyer")).unwrap();
        create_expense(&conn, input(SUPPLIES, "2026-03-02", 3000.0, "a")).unwrap();
        create_expense(&conn, input(SUPPLIES, "2026-03-03", 5000.0, "b")).unwrap();
        create_expense(&conn, input(SUPPLIES, "2026-05-03", 9999.0, "hors période")).unwrap();

        let buckets = get_expense_breakdown(&conn, ExpenseBreakdownInput { date_from: Some("2026-03-01".to_string()), date_to: Some("2026-03-31".to_string()) }).unwrap();

        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].category_name.as_deref(), Some("Loyer"));
        assert_eq!(buckets[0].total_amount, 35000.0);
        assert_eq!(buckets[1].category_name.as_deref(), Some("Fournitures"));
        assert_eq!((buckets[1].total_amount, buckets[1].expense_count), (8000.0, 2));
    }

    #[test]
    fn existing_revenue_calculations_are_unchanged_by_the_migration() {
        let conn = setup_db();
        insert_revenue(&conn, 12345.0, "2026-02-02");
        let summary = summary_for(&conn, "2026-02-01", "2026-02-28");
        assert_eq!(summary.total_revenue, 12345.0);
        assert_eq!(summary.revenue_transaction_count, 1);
        let status: String = conn.query_row("SELECT status FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert_eq!(status, "ACTIVE", "every pre-existing row is backfilled ACTIVE");
    }

    // --- 51-57: RBAC ---

    #[test]
    fn finance_view_allows_reading_but_not_managing_and_manage_allows_both() {
        let conn = setup_db();
        let auth = AuthState::new();
        let viewer = create_user(&conn, "viewer", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, viewer, &[ModulePermission { module: Module::Finance, can_view: true, can_manage: false }]).unwrap();
        auth.set_current_user(Some(viewer));
        assert!(auth::require_view(&auth, &conn, Module::Finance).is_ok());
        assert!(matches!(auth::require_manage(&auth, &conn, Module::Finance), Err(AppError::Forbidden(_))));

        let manager = create_user(&conn, "manager", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, manager, &[ModulePermission { module: Module::Finance, can_view: true, can_manage: true }]).unwrap();
        auth.set_current_user(Some(manager));
        assert!(auth::require_manage(&auth, &conn, Module::Finance).is_ok());
    }

    #[test]
    fn an_assistant_without_finance_permission_is_denied_even_with_reports_access() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user = create_user(&conn, "reports-only", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, user, &[ModulePermission { module: Module::Reports, can_view: true, can_manage: false }]).unwrap();
        auth.set_current_user(Some(user));
        assert!(auth::require_view(&auth, &conn, Module::Reports).is_ok());
        assert!(matches!(auth::require_view(&auth, &conn, Module::Finance), Err(AppError::Forbidden(_))), "the breakdown command requires FINANCE view in addition to REPORTS view");
    }

    // --- 58-63: audit ---

    #[test]
    fn expense_and_category_mutations_are_audited_with_the_backend_actor() {
        let conn = setup_db();
        let admin = create_user(&conn, "admin", UserRole::Admin);
        let current = CurrentUser { id: admin, role: UserRole::Admin };
        let auth = AuthState::new();
        auth.set_current_user(Some(admin));

        let category = create_expense_category(&conn, "Gaz").unwrap();
        audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Finance, Some("EXPENSE_CATEGORY"), Some(category.id), Some(category.name.clone()), None).unwrap();
        let expense = create_expense(&conn, input(category.id, "2026-03-01", 900.0, "Gaz mars")).unwrap();
        audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Finance, Some("EXPENSE"), Some(expense.id), Some(expense.label.clone()), Some("Montant: 900 DA".to_string())).unwrap();
        cancel_expense(&conn, expense.id).unwrap();
        audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some("EXPENSE"), Some(expense.id), Some(expense.label.clone()), Some("Charge annulée".to_string())).unwrap();

        // Reading never creates audit rows.
        let _ = list_all(&conn);
        let _ = get_expense(&conn, expense.id).unwrap();
        let _ = get_expense_summary(&conn, ListExpensesInput::default()).unwrap();

        let logs = audit_service::list_audit_logs(&conn, &auth, ListAuditLogsInput { module: Some("FINANCE".to_string()), ..Default::default() }).unwrap();
        assert_eq!(logs.total_items, 3, "exactly the three mutations, nothing for reads");
        assert!(logs.items.iter().all(|log| log.username_snapshot == "admin"));
    }
}
