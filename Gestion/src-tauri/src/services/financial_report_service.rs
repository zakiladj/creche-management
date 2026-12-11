//! Service layer for Financial Analytics (Phase 12.3) — a deliberately
//! separate file from `financial_transaction_service.rs` (see
//! `financial_report_repository.rs`'s own top-of-file note for why).
//! Every function here is read-only: none of them call any mutation
//! function in `financial_transaction_service.rs`/`_repository.rs`,
//! and nothing in this file can create/update/delete a
//! `financial_transactions` row.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::financial_report::{
    ClassRevenueBucket, FinancialReportRow, FinancialReportSummary, FinancialTrendResult, PaymentMethodRevenueBucket, TrendGranularity,
};
use crate::models::financial_transaction::{PaymentMethod, TransactionType};
use crate::models::subscription_plan::DayType;
use crate::models::PagedResult;
use crate::repositories::financial_report_repository::{self, FinancialReportFilter, FinancialReportListFilter};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "ft.entry_date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

/// Daily trend buckets stay at or under the "~31 points for one month"
/// target named by this phase's own spec.
const DAILY_GRANULARITY_MAX_SPAN_DAYS: i64 = 31;
/// Weekly trend buckets stay within the "12–16 points for practical
/// ranges" target (112 days = 16 full Monday-starting weeks).
const WEEKLY_GRANULARITY_MAX_SPAN_DAYS: i64 = 112;

/// Duplicated from `attendance_report_service`/`subscription_payment_report_service`
/// (private in both, both files off-limits to modify this phase) —
/// format validation only (`YYYY-MM-DD`, real calendar date).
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

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

/// Same convention as `attendance_report_service::validate_date_range`/
/// `subscription_payment_report_service::validate_date_range`.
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

/// Same as `validate_date_range`, but both bounds are mandatory — the
/// trend chart has no sensible default range of its own to fall back
/// to; the frontend always resolves a concrete range via
/// `period-presets.ts::resolvePeriodPreset` before calling this.
fn require_date_range(date_from: &Option<String>, date_to: &Option<String>) -> Result<(String, String), AppError> {
    let (date_from, date_to) = validate_date_range(date_from, date_to)?;
    let date_from = date_from.ok_or_else(|| AppError::Validation("date_from is required".to_string()))?;
    let date_to = date_to.ok_or_else(|| AppError::Validation("date_to is required".to_string()))?;
    Ok((date_from, date_to))
}

fn parse_transaction_type(value: &str) -> Result<TransactionType, AppError> {
    TransactionType::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_day_type(value: &str) -> Result<DayType, AppError> {
    DayType::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_payment_method(value: &str) -> Result<PaymentMethod, AppError> {
    PaymentMethod::parse(value.trim()).map_err(AppError::Validation)
}

/// Raw input shared by every command in this file — every field
/// optional, an absent filter means "no restriction on this
/// dimension" (same convention as every prior report phase).
/// `date_from`/`date_to` bind to `financial_transactions.entry_date`
/// — the only date this report ever has.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct FinancialReportFilterInput {
    pub transaction_type: Option<String>,
    pub category_id: Option<i64>,
    pub payment_method: Option<String>,
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

fn build_filter(input: &FinancialReportFilterInput) -> Result<FinancialReportFilter, AppError> {
    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let transaction_type = match normalize_optional(&input.transaction_type) {
        Some(raw) => Some(parse_transaction_type(&raw)?),
        None => None,
    };
    let day_type = match normalize_optional(&input.day_type) {
        Some(raw) => Some(parse_day_type(&raw)?),
        None => None,
    };
    let payment_method = match normalize_optional(&input.payment_method) {
        Some(raw) => Some(parse_payment_method(&raw)?),
        None => None,
    };

    Ok(FinancialReportFilter {
        transaction_type,
        category_id: input.category_id,
        payment_method,
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type,
        child_id: input.child_id,
        date_from,
        date_to,
    })
}

/// Returns one `FinancialReportSummary` for `input` — backs the
/// Finances report's own top-level stat cards (Recettes/Dépenses/
/// Solde/Transactions).
pub(crate) fn get_financial_report_summary(conn: &Connection, input: FinancialReportFilterInput) -> Result<FinancialReportSummary, AppError> {
    let filter = build_filter(&input)?;
    Ok(financial_report_repository::get_financial_report_summary(conn, &filter)?)
}

/// Raw input for `list_financial_report` — `FinancialReportFilterInput`
/// plus pagination/sort.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct FinancialReportListInput {
    pub transaction_type: Option<String>,
    pub category_id: Option<i64>,
    pub payment_method: Option<String>,
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<String>,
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

/// Normalizes `input` and returns one page of financial report rows
/// (every `source_type` — see `financial_report_repository.rs`'s own
/// top-of-file note on why this differs from Phase 12.2's Payment Report).
pub(crate) fn list_financial_report(conn: &Connection, input: FinancialReportListInput) -> Result<PagedResult<FinancialReportRow>, AppError> {
    let filter = build_filter(&FinancialReportFilterInput {
        transaction_type: input.transaction_type,
        category_id: input.category_id,
        payment_method: input.payment_method,
        class_id: input.class_id,
        subscription_plan_id: input.subscription_plan_id,
        day_type: input.day_type,
        child_id: input.child_id,
        date_from: input.date_from,
        date_to: input.date_to,
    })?;

    let (page, page_size) = validate_page_and_size(input.page, input.page_size)?;

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(raw) => financial_report_repository::resolve_financial_report_sort_column(&raw)
            .ok_or_else(|| AppError::Validation(format!("unknown sort field '{raw}'")))?,
        None => DEFAULT_SORT_COLUMN,
    };
    let sort_direction = resolve_sort_direction(&input.sort_direction);

    let (items, total_items) =
        financial_report_repository::list_financial_report(conn, &FinancialReportListFilter { filter, sort_column, sort_direction, page, page_size })?;

    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Chooses the trend chart's bucket size from the requested range's
/// span — short range (≤31 days) → daily, medium (≤112 days, 16
/// Monday-starting weeks) → weekly, otherwise → monthly. The one place
/// this decision is made; the frontend never re-derives it.
fn choose_trend_granularity(conn: &Connection, date_from: &str, date_to: &str) -> Result<TrendGranularity, AppError> {
    let span_days = financial_report_repository::inclusive_day_span(conn, date_from, date_to)?;

    Ok(if span_days <= DAILY_GRANULARITY_MAX_SPAN_DAYS {
        TrendGranularity::Daily
    } else if span_days <= WEEKLY_GRANULARITY_MAX_SPAN_DAYS {
        TrendGranularity::Weekly
    } else {
        TrendGranularity::Monthly
    })
}

/// Returns the financial trend chart's series for `input` —
/// `date_from`/`date_to` are mandatory here (see `require_date_range`'s
/// own doc comment). Backs the "Évolution financière" chart.
pub(crate) fn get_financial_trend(conn: &Connection, input: FinancialReportFilterInput) -> Result<FinancialTrendResult, AppError> {
    let (date_from, date_to) = require_date_range(&input.date_from, &input.date_to)?;
    let filter = build_filter(&FinancialReportFilterInput { date_from: Some(date_from.clone()), date_to: Some(date_to.clone()), ..input })?;

    let granularity = choose_trend_granularity(conn, &date_from, &date_to)?;
    let points = financial_report_repository::get_financial_trend(conn, &filter, &date_from, &date_to, granularity)?;

    Ok(FinancialTrendResult { granularity, points })
}

/// Returns the "revenue by payment method" composition chart's buckets
/// for `input`. Backs the "Répartition des recettes" chart's default view.
pub(crate) fn get_revenue_by_payment_method(conn: &Connection, input: FinancialReportFilterInput) -> Result<Vec<PaymentMethodRevenueBucket>, AppError> {
    let filter = build_filter(&input)?;
    Ok(financial_report_repository::get_revenue_by_payment_method(conn, &filter)?)
}

/// Returns the "revenue by class" composition chart's buckets for `input`.
pub(crate) fn get_revenue_by_class(conn: &Connection, input: FinancialReportFilterInput) -> Result<Vec<ClassRevenueBucket>, AppError> {
    let filter = build_filter(&input)?;
    Ok(financial_report_repository::get_revenue_by_class(conn, &filter)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::subscription_plan::{SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::financial_transaction_repository::{self, RegisterSubscriptionPaymentInput};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection) -> i64 {
        child_repository::insert_child(
            conn,
            &NewChild {
                first_name: "Ahmed".to_string(),
                last_name: "Doe".to_string(),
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

    fn create_test_plan(conn: &Connection, price: f64) -> i64 {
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
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id
    }

    fn create_subscription(conn: &Connection, child_id: i64, plan_id: i64, amount_paid: f64) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription { child_id, subscription_id: plan_id, start_date: "2026-01-01".to_string(), end_date: "2026-01-31".to_string(), amount_paid: Some(amount_paid), status: ChildSubscriptionStatus::Active },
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
        let new_status =
            if new_remaining <= 0.0 { crate::models::child_subscription::PaymentStatus::Paid } else { crate::models::child_subscription::PaymentStatus::Partial };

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
    fn get_financial_report_summary_applies_filters() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn);
        let sub_id = create_subscription(&conn, child_id, plan_id, 10000.0);
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05");

        let summary = get_financial_report_summary(&conn, FinancialReportFilterInput { child_id: Some(child_id), ..Default::default() }).unwrap();

        assert_eq!(summary.total_revenue, 10000.0);
    }

    #[test]
    fn rejects_an_invalid_date_range() {
        let conn = setup_db();

        let result = get_financial_report_summary(
            &conn,
            FinancialReportFilterInput { date_from: Some("2026-02-01".to_string()), date_to: Some("2026-01-01".to_string()), ..Default::default() },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_malformed_date() {
        let conn = setup_db();

        let result = get_financial_report_summary(&conn, FinancialReportFilterInput { date_from: Some("01/02/2026".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_transaction_type() {
        let conn = setup_db();

        let result = get_financial_report_summary(&conn, FinancialReportFilterInput { transaction_type: Some("PROFIT".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_financial_report_rejects_an_unknown_sort_field() {
        let conn = setup_db();

        let result = list_financial_report(&conn, FinancialReportListInput { sort_by: Some("id; DROP TABLE financial_transactions".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_financial_report_rejects_page_size_over_max() {
        let conn = setup_db();

        let result = list_financial_report(&conn, FinancialReportListInput { page_size: Some(101), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_financial_trend_rejects_a_missing_date_range() {
        let conn = setup_db();

        let result = get_financial_trend(&conn, FinancialReportFilterInput::default());

        assert!(matches!(result, Err(AppError::Validation(_))), "the trend chart has no sensible default range");
    }

    #[test]
    fn get_financial_trend_chooses_daily_granularity_for_a_short_range() {
        let conn = setup_db();

        let result = get_financial_trend(
            &conn,
            FinancialReportFilterInput { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-10".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(result.granularity, TrendGranularity::Daily);
        assert_eq!(result.points.len(), 10);
    }

    #[test]
    fn get_financial_trend_chooses_weekly_granularity_for_a_medium_range() {
        let conn = setup_db();

        let result = get_financial_trend(
            &conn,
            FinancialReportFilterInput { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-03-01".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(result.granularity, TrendGranularity::Weekly);
    }

    #[test]
    fn get_financial_trend_chooses_monthly_granularity_for_a_long_range() {
        let conn = setup_db();

        let result = get_financial_trend(
            &conn,
            FinancialReportFilterInput { date_from: Some("2025-01-01".to_string()), date_to: Some("2026-06-30".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(result.granularity, TrendGranularity::Monthly);
    }

    #[test]
    fn get_financial_trend_empty_period_returns_zero_safe_points() {
        let conn = setup_db();

        let result = get_financial_trend(
            &conn,
            FinancialReportFilterInput { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-05".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(result.points.len(), 5);
        assert!(result.points.iter().all(|point| point.revenue == 0.0 && point.expenses == 0.0));
    }

    #[test]
    fn get_revenue_by_payment_method_applies_filters() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn);
        let sub_id = create_subscription(&conn, child_id, plan_id, 10000.0);
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05");

        let buckets = get_revenue_by_payment_method(
            &conn,
            FinancialReportFilterInput { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-31".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(buckets.len(), 1);
        assert_eq!(buckets[0].revenue, 10000.0);
    }

    #[test]
    fn get_revenue_by_class_returns_empty_for_no_data() {
        let conn = setup_db();

        let buckets = get_revenue_by_class(&conn, FinancialReportFilterInput::default()).unwrap();

        assert!(buckets.is_empty());
    }
}
