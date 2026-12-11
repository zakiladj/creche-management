//! Service layer for Subscription & Payment Reports (Phase 12.2) — a
//! deliberately separate file from `child_subscription_service.rs`/
//! `financial_transaction_service.rs` (see
//! `subscription_payment_report_repository.rs`'s own top-of-file note
//! for why). Every function here is read-only: none of them call any
//! mutation function in either of those two services, and nothing in
//! this file can create/update/delete a `child_subscriptions` or
//! `financial_transactions` row.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::child_subscription::{ChildSubscriptionStatus, PaymentStatus};
use crate::models::financial_transaction::PaymentMethod;
use crate::models::subscription_payment_report::{PaymentReportRow, PaymentReportSummary, SubscriptionReportRow, SubscriptionReportSummary};
use crate::models::subscription_plan::DayType;
use crate::models::PagedResult;
use crate::repositories::subscription_payment_report_repository::{
    self, PaymentReportListFilter, PaymentTransactionFilter, SubscriptionReportFilter, SubscriptionReportListFilter,
};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SUBSCRIPTION_SORT_COLUMN: &str = "cs.start_date";
const DEFAULT_PAYMENT_SORT_COLUMN: &str = "ft.entry_date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

/// Duplicated from `attendance_report_service`/`financial_transaction_service`
/// (private in both, and both files are off-limits to modify this
/// phase) — format validation only (`YYYY-MM-DD`, real calendar date).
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
        2 => {
            if is_leap_year {
                29
            } else {
                28
            }
        }
        _ => unreachable!("month already validated to be 1..=12"),
    };

    if day < 1 || day > days_in_month {
        return Err(invalid());
    }

    Ok(value.to_string())
}

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

/// Validates an optional `(date_from, date_to)` pair — each, if
/// present, must be a real calendar date, and when both are present
/// `date_from` must not be after `date_to` — `AppError::Validation`
/// otherwise. Same convention `attendance_report_service::validate_date_range`
/// already established in Phase 12.1.
fn validate_date_range(date_from: &Option<String>, date_to: &Option<String>) -> Result<(Option<String>, Option<String>), AppError> {
    let date_from = match normalize_optional(date_from) {
        Some(raw) => Some(parse_iso_date("date_from", &raw)?),
        None => None,
    };
    let date_to = match normalize_optional(date_to) {
        Some(raw) => Some(parse_iso_date("date_to", &raw)?),
        None => None,
    };

    if let (Some(from), Some(to)) = (&date_from, &date_to) {
        if from > to {
            return Err(AppError::Validation("date_from must not be after date_to".to_string()));
        }
    }

    Ok((date_from, date_to))
}

fn parse_day_type(value: &str) -> Result<DayType, AppError> {
    DayType::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_payment_status(value: &str) -> Result<PaymentStatus, AppError> {
    PaymentStatus::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_payment_method(value: &str) -> Result<PaymentMethod, AppError> {
    PaymentMethod::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_subscription_status(value: &str) -> Result<ChildSubscriptionStatus, AppError> {
    ChildSubscriptionStatus::parse(value.trim()).map_err(AppError::Validation)
}

// --- Subscription Report ---

/// Raw input shared by `get_subscription_report_summary`/
/// `list_subscription_report` — every field optional, an absent
/// filter means "no restriction on this dimension", same convention
/// as `AttendanceReportFilterInput` (Phase 12.1). `date_from`/
/// `date_to` are a *subscription activity* overlap filter (does the
/// subscription's own `[start_date, end_date]` range overlap this
/// window) — never a transaction date; see `PaymentReportFilterInput`
/// for the one that is.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct SubscriptionReportFilterInput {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
    pub payment_status: Option<String>,
    pub subscription_status: Option<String>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

fn build_subscription_filter(input: &SubscriptionReportFilterInput) -> Result<SubscriptionReportFilter, AppError> {
    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let day_type = match normalize_optional(&input.day_type) {
        Some(raw) => Some(parse_day_type(&raw)?),
        None => None,
    };
    let payment_status = match normalize_optional(&input.payment_status) {
        Some(raw) => Some(parse_payment_status(&raw)?),
        None => None,
    };
    let subscription_status = match normalize_optional(&input.subscription_status) {
        Some(raw) => Some(parse_subscription_status(&raw)?),
        None => None,
    };

    Ok(SubscriptionReportFilter {
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type,
        payment_status,
        subscription_status,
        child_id: input.child_id,
        date_from,
        date_to,
    })
}

/// Returns one `SubscriptionReportSummary` for every `child_subscriptions`
/// row matching `input` — backs the Subscription Report's own
/// top-level stat cards.
pub(crate) fn get_subscription_report_summary(
    conn: &Connection,
    input: SubscriptionReportFilterInput,
) -> Result<SubscriptionReportSummary, AppError> {
    let filter = build_subscription_filter(&input)?;
    Ok(subscription_payment_report_repository::get_subscription_report_summary(conn, &filter)?)
}

/// Raw input for `list_subscription_report` — `SubscriptionReportFilterInput`
/// plus pagination/sort.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct SubscriptionReportListInput {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
    pub payment_status: Option<String>,
    pub subscription_status: Option<String>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

fn validate_page_and_size(page: Option<u32>, page_size: Option<u32>) -> Result<(u32, u32), AppError> {
    let page = page.unwrap_or(DEFAULT_PAGE);
    if page < 1 {
        return Err(AppError::Validation("page must be at least 1".to_string()));
    }

    let page_size = page_size.unwrap_or(DEFAULT_PAGE_SIZE);
    if page_size < 1 {
        return Err(AppError::Validation("page_size must be at least 1".to_string()));
    }
    if page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation(format!("page_size must not exceed {MAX_PAGE_SIZE}")));
    }

    Ok((page, page_size))
}

fn resolve_sort_direction(value: &Option<String>) -> &'static str {
    match normalize_optional(value).as_deref() {
        Some("ASC") | Some("asc") => "ASC",
        _ => DEFAULT_SORT_DIRECTION,
    }
}

/// Normalizes `input` and returns one page of subscription report rows.
pub(crate) fn list_subscription_report(
    conn: &Connection,
    input: SubscriptionReportListInput,
) -> Result<PagedResult<SubscriptionReportRow>, AppError> {
    let filter = build_subscription_filter(&SubscriptionReportFilterInput {
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type: input.day_type,
        payment_status: input.payment_status,
        subscription_status: input.subscription_status,
        child_id: input.child_id,
        date_from: input.date_from,
        date_to: input.date_to,
    })?;

    let (page, page_size) = validate_page_and_size(input.page, input.page_size)?;

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(raw) => subscription_payment_report_repository::resolve_subscription_sort_column(&raw)
            .ok_or_else(|| AppError::Validation(format!("unknown sort field '{raw}'")))?,
        None => DEFAULT_SUBSCRIPTION_SORT_COLUMN,
    };
    let sort_direction = resolve_sort_direction(&input.sort_direction);

    let (items, total_items) = subscription_payment_report_repository::list_subscription_report(
        conn,
        &SubscriptionReportListFilter { filter, sort_column, sort_direction, page, page_size },
    )?;

    Ok(PagedResult::new(items, page, page_size, total_items))
}

// --- Payment Report ---

/// Raw input shared by `get_payment_report_summary`/
/// `list_payment_report`. `date_from`/`date_to` bind to
/// `financial_transactions.entry_date` — never a subscription's own
/// `start_date`/`end_date` (this phase's own explicit "payment reports
/// use transaction dates" rule).
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct PaymentReportFilterInput {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
    pub payment_status: Option<String>,
    pub payment_method: Option<String>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

fn build_payment_filter(input: &PaymentReportFilterInput) -> Result<PaymentTransactionFilter, AppError> {
    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let day_type = match normalize_optional(&input.day_type) {
        Some(raw) => Some(parse_day_type(&raw)?),
        None => None,
    };
    let payment_status = match normalize_optional(&input.payment_status) {
        Some(raw) => Some(parse_payment_status(&raw)?),
        None => None,
    };
    let payment_method = match normalize_optional(&input.payment_method) {
        Some(raw) => Some(parse_payment_method(&raw)?),
        None => None,
    };

    Ok(PaymentTransactionFilter {
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type,
        payment_status,
        payment_method,
        child_id: input.child_id,
        date_from,
        date_to,
    })
}

/// Returns one `PaymentReportSummary` for `input` — composes two
/// genuinely different aggregates (see `models/subscription_payment_report.rs`'s
/// own top-of-file note): the *subscription-level* expected/remaining/
/// paid-status picture (never date-bound, scoped by
/// class/plan/day_type/payment_status/child only) and the
/// *transaction-level*, period-bound cash-flow figures (scoped by the
/// same filters plus `date_from`/`date_to`/`payment_method`). Neither
/// half double-counts: the subscription half counts each
/// `child_subscriptions` row once regardless of how many payments it
/// has had; the transaction half counts each `financial_transactions`
/// row once.
pub(crate) fn get_payment_report_summary(conn: &Connection, input: PaymentReportFilterInput) -> Result<PaymentReportSummary, AppError> {
    let transaction_filter = build_payment_filter(&input)?;

    // The subscription-level half reuses the exact same filter
    // dimensions (class/plan/day_type/payment_status/child) but never
    // the date range — see this function's own doc comment.
    let subscription_filter = SubscriptionReportFilter {
        class_id: transaction_filter.class_id,
        subscription_plan_id: transaction_filter.subscription_plan_id,
        day_type: transaction_filter.day_type,
        payment_status: transaction_filter.payment_status,
        subscription_status: None,
        child_id: transaction_filter.child_id,
        date_from: None,
        date_to: None,
    };
    let subscription_summary = subscription_payment_report_repository::get_subscription_report_summary(conn, &subscription_filter)?;

    let (transaction_count, total_collected) = subscription_payment_report_repository::get_payment_transaction_summary(conn, &transaction_filter)?;

    Ok(PaymentReportSummary {
        total_expected_amount: subscription_summary.total_expected_amount,
        total_remaining_amount: subscription_summary.total_remaining_amount,
        paid_count: subscription_summary.paid_count,
        partial_count: subscription_summary.partial_count,
        unpaid_count: subscription_summary.unpaid_count,
        transaction_count,
        total_collected,
    })
}

/// Raw input for `list_payment_report` — `PaymentReportFilterInput`
/// plus pagination/sort.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct PaymentReportListInput {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
    pub payment_status: Option<String>,
    pub payment_method: Option<String>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

/// Normalizes `input` and returns one page of payment report rows
/// (always `source_type = 'CHILD_SUBSCRIPTION'` transactions).
pub(crate) fn list_payment_report(conn: &Connection, input: PaymentReportListInput) -> Result<PagedResult<PaymentReportRow>, AppError> {
    let filter = build_payment_filter(&PaymentReportFilterInput {
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type: input.day_type,
        payment_status: input.payment_status,
        payment_method: input.payment_method,
        child_id: input.child_id,
        date_from: input.date_from,
        date_to: input.date_to,
    })?;

    let (page, page_size) = validate_page_and_size(input.page, input.page_size)?;

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(raw) => subscription_payment_report_repository::resolve_payment_sort_column(&raw)
            .ok_or_else(|| AppError::Validation(format!("unknown sort field '{raw}'")))?,
        None => DEFAULT_PAYMENT_SORT_COLUMN,
    };
    let sort_direction = resolve_sort_direction(&input.sort_direction);

    let (items, total_items) = subscription_payment_report_repository::list_payment_report(
        conn,
        &PaymentReportListFilter { filter, sort_column, sort_direction, page, page_size },
    )?;

    Ok(PagedResult::new(items, page, page_size, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::models::subscription_plan::{SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
    use crate::repositories::financial_transaction_repository::{self, RegisterSubscriptionPaymentInput};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection, last_name: &str, class_id: Option<i64>) -> i64 {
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
                class_id,
            },
        )
        .unwrap()
        .id
    }

    fn create_test_class(conn: &Connection) -> i64 {
        let teacher_id = employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Benali".to_string(),
                phone: "0555000000".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                employee_type: EmployeeType::Teacher,
                status: EmployeeStatus::Active,
                barcode_code: None,
                salary: None,
                level: None,
                hire_date: None,
            },
        )
        .unwrap()
        .id;

        class_repository::create_class(
            conn,
            &NewClass {
                teacher_id,
                name: "Petite Section".to_string(),
                level: "Petite section".to_string(),
                capacity: 20,
                description: None,
                school_year: "2026-2027".to_string(),
            },
        )
        .unwrap()
        .id
    }

    fn create_test_plan(conn: &Connection, day_type: DayType, price: f64) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Test".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type,
            },
        )
        .unwrap()
        .id
    }

    fn create_subscription(conn: &Connection, child_id: i64, plan_id: i64, start_date: &str, end_date: &str, amount_paid: Option<f64>) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: start_date.to_string(),
                end_date: end_date.to_string(),
                amount_paid,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
        .id
    }

    fn register_payment(conn: &mut Connection, child_subscription_id: i64, amount: f64, entry_date: &str) {
        let snapshot = financial_transaction_repository::get_subscription_payment_snapshot(conn, child_subscription_id).unwrap().unwrap();
        let already_paid = snapshot.paid_amount.unwrap_or(0.0);
        let final_amount = snapshot.final_amount.unwrap();
        let new_paid = already_paid + amount;
        let new_remaining = (final_amount - new_paid).max(0.0);
        let new_status = if new_remaining <= 0.0 { PaymentStatus::Paid } else { PaymentStatus::Partial };

        financial_transaction_repository::record_subscription_payment(
            conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id,
                amount,
                entry_date: entry_date.to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: new_paid,
                new_remaining_amount: new_remaining,
                new_payment_status: new_status,
            },
        )
        .unwrap();
    }

    #[test]
    fn get_subscription_report_summary_applies_filters() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));

        let summary = get_subscription_report_summary(&conn, SubscriptionReportFilterInput { subscription_plan_id: Some(plan_id), ..Default::default() }).unwrap();

        assert_eq!(summary.total_subscriptions, 1);
    }

    #[test]
    fn rejects_an_invalid_date_range() {
        let conn = setup_db();

        let result = get_subscription_report_summary(
            &conn,
            SubscriptionReportFilterInput { date_from: Some("2026-02-01".to_string()), date_to: Some("2026-01-01".to_string()), ..Default::default() },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_malformed_date() {
        let conn = setup_db();

        let result = get_subscription_report_summary(&conn, SubscriptionReportFilterInput { date_from: Some("01/02/2026".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_day_type() {
        let conn = setup_db();

        let result = get_subscription_report_summary(&conn, SubscriptionReportFilterInput { day_type: Some("ALL_DAY".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_subscription_report_rejects_an_unknown_sort_field() {
        let conn = setup_db();

        let result = list_subscription_report(&conn, SubscriptionReportListInput { sort_by: Some("id; DROP TABLE child_subscriptions".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_subscription_report_rejects_page_size_over_max() {
        let conn = setup_db();

        let result = list_subscription_report(&conn, SubscriptionReportListInput { page_size: Some(101), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_payment_report_summary_combines_subscription_and_transaction_aggregates() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05");
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20");

        let summary = get_payment_report_summary(&conn, PaymentReportFilterInput::default()).unwrap();

        // Subscription-level: 1 subscription, fully paid, never counted twice for its 2 payments.
        assert_eq!(summary.paid_count, 1);
        assert_eq!(summary.total_remaining_amount, 0.0);
        // Transaction-level: both real payment events counted.
        assert_eq!(summary.transaction_count, 2);
        assert_eq!(summary.total_collected, 10000.0);
    }

    #[test]
    fn get_payment_report_summary_date_range_scopes_only_the_transaction_half() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05");
        register_payment(&mut conn, sub_id, 6000.0, "2026-02-20");

        let summary = get_payment_report_summary(
            &conn,
            PaymentReportFilterInput { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-31".to_string()), ..Default::default() },
        )
        .unwrap();

        // Transaction half is narrowed by the date range.
        assert_eq!(summary.transaction_count, 1);
        assert_eq!(summary.total_collected, 4000.0);
        // Subscription half is a current-state snapshot, never narrowed by the date filter.
        assert_eq!(summary.total_remaining_amount, 0.0);
        assert_eq!(summary.paid_count, 1);
    }

    #[test]
    fn get_payment_report_summary_class_plan_day_type_filters_apply_to_both_halves() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let plan_id = create_test_plan(&conn, DayType::HalfDay, 5000.0);
        let child_id = create_test_child(&mut conn, "Doe", Some(class_id));
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(5000.0));
        register_payment(&mut conn, sub_id, 5000.0, "2026-01-05");

        let other_plan = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let other_child = create_test_child(&mut conn, "Kadi", None);
        let other_sub = create_subscription(&conn, other_child, other_plan, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, other_sub, 10000.0, "2026-01-05");

        let summary = get_payment_report_summary(&conn, PaymentReportFilterInput { class_id: Some(class_id), ..Default::default() }).unwrap();

        assert_eq!(summary.paid_count, 1);
        assert_eq!(summary.transaction_count, 1);
        assert_eq!(summary.total_collected, 5000.0);
    }

    #[test]
    fn list_payment_report_pagination_is_correct() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 50000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(50000.0));
        for day in 1..=3 {
            register_payment(&mut conn, sub_id, 1000.0, &format!("2026-01-{day:02}"));
        }

        let result = list_payment_report(&conn, PaymentReportListInput { page: Some(1), page_size: Some(2), sort_by: Some("entry_date".to_string()), sort_direction: Some("ASC".to_string()), ..Default::default() }).unwrap();

        assert_eq!(result.total_items, 3);
        assert_eq!(result.items.len(), 2);
    }

    #[test]
    fn empty_result_produces_a_safe_zero_summary() {
        let conn = setup_db();

        let summary = get_payment_report_summary(&conn, PaymentReportFilterInput { child_id: Some(999), ..Default::default() }).unwrap();

        assert_eq!(summary.transaction_count, 0);
        assert_eq!(summary.total_collected, 0.0);
        assert_eq!(summary.total_expected_amount, 0.0);
        assert_eq!(summary.paid_count, 0);
        assert_eq!(summary.partial_count, 0);
        assert_eq!(summary.unpaid_count, 0);
    }
}
