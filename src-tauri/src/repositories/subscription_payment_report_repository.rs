//! Repository layer for Subscription & Payment Reports (Phase 12.2) —
//! read-only aggregation over the existing `child_subscriptions`/
//! `subscription_plans`/`financial_transactions` tables. Deliberately
//! a separate file from `child_subscription_repository.rs`/
//! `financial_transaction_repository.rs` (815/643+ lines already, each
//! owning a full mutation surface), the same "mutation vs. read-only
//! analytics stay in separate files" architecture
//! `attendance_report_repository.rs` already established in Phase
//! 12.1. No new table, no new migration, no new index: every value
//! here is aggregated live, and the existing
//! `idx_child_subscriptions_child_id`/`idx_child_subscriptions_subscription_id`
//! (migration 0009) and `idx_financial_transactions_entry_date`/
//! `idx_financial_transactions_source` (migration 0011) indexes were
//! inspected and confirmed sufficient — this project's realistic data
//! volume (one crèche's own multi-year history) never grows large
//! enough for a full scan of either table to matter, even on the
//! target mechanical-HDD hardware.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::child_subscription::{ChildSubscriptionStatus, PaymentStatus};
use crate::models::financial_transaction::PaymentMethod;
use crate::models::subscription_payment_report::{PaymentReportRow, SubscriptionReportRow, SubscriptionReportSummary};
use crate::models::subscription_plan::DayType;

// --- Subscription Report ---

const SUBSCRIPTION_BASE_QUERY: &str = "
    FROM child_subscriptions cs
    JOIN children c ON c.id = cs.child_id
    JOIN subscription_plans sp ON sp.id = cs.subscription_id
    LEFT JOIN classes cls ON cls.id = c.class_id
";

const SUBSCRIPTION_ROW_SELECT_COLUMNS: &str = "cs.id, cs.child_id, c.first_name, c.last_name, c.registration_number, \
     c.class_id, cls.name, cs.subscription_id, sp.title, sp.day_type, cs.start_date, cs.end_date, \
     cs.status, cs.amount_paid, cs.paid_amount, cs.remaining_amount, cs.payment_status";

/// Columns allowed in `ORDER BY` for `list_subscription_report`.
const SUBSCRIPTION_SORT_COLUMNS: &[(&str, &str)] = &[
    ("start_date", "cs.start_date"),
    ("end_date", "cs.end_date"),
    ("created_at", "cs.created_at"),
];

pub(crate) fn resolve_subscription_sort_column(name: &str) -> Option<&'static str> {
    SUBSCRIPTION_SORT_COLUMNS.iter().find(|(field, _)| *field == name).map(|(_, column)| *column)
}

fn map_row_to_subscription_report_row(row: &Row) -> rusqlite::Result<SubscriptionReportRow> {
    Ok(SubscriptionReportRow {
        child_subscription_id: row.get(0)?,
        child_id: row.get(1)?,
        child_first_name: row.get(2)?,
        child_last_name: row.get(3)?,
        registration_number: row.get(4)?,
        class_id: row.get(5)?,
        class_name: row.get(6)?,
        subscription_plan_id: row.get(7)?,
        plan_title: row.get(8)?,
        day_type: row.get(9)?,
        start_date: row.get(10)?,
        end_date: row.get(11)?,
        subscription_status: row.get(12)?,
        expected_amount: row.get(13)?,
        paid_amount: row.get(14)?,
        remaining_amount: row.get(15)?,
        payment_status: row.get(16)?,
    })
}

/// Already-validated filters shared by the Subscription Report's own
/// summary/list AND reused, unmodified, by the Payment Report's own
/// *subscription-level* summary half (see `models/subscription_payment_report.rs`'s
/// own top-of-file note on why that half is never date-bound — the
/// Payment Report simply never sets `date_from`/`date_to` here).
/// `class_id` filters on the child's *current* class
/// (`children.class_id`) — `child_subscriptions` has no class column
/// of its own to filter on historically; see this file's own
/// module-level doc comment.
#[derive(Debug, Default)]
pub(crate) struct SubscriptionReportFilter {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<DayType>,
    pub payment_status: Option<PaymentStatus>,
    pub subscription_status: Option<ChildSubscriptionStatus>,
    pub child_id: Option<i64>,
    /// Subscription *activity* overlap test — `None` on either side
    /// leaves that bound open. Used by the Subscription Report only;
    /// the Payment Report's own subscription-level summary never sets
    /// these two fields.
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

fn build_subscription_conditions(filter: &SubscriptionReportFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(class_id) = filter.class_id {
        conditions.push("c.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(subscription_plan_id) = filter.subscription_plan_id {
        conditions.push("cs.subscription_id = ?".to_string());
        params.push(Box::new(subscription_plan_id));
    }

    if let Some(day_type) = filter.day_type {
        conditions.push("sp.day_type = ?".to_string());
        params.push(Box::new(day_type));
    }

    if let Some(payment_status) = filter.payment_status {
        conditions.push("cs.payment_status = ?".to_string());
        params.push(Box::new(payment_status));
    }

    if let Some(subscription_status) = filter.subscription_status {
        conditions.push("cs.status = ?".to_string());
        params.push(Box::new(subscription_status));
    }

    if let Some(child_id) = filter.child_id {
        conditions.push("cs.child_id = ?".to_string());
        params.push(Box::new(child_id));
    }

    // Overlap test: this subscription's own [start_date, end_date]
    // range intersects the requested [date_from, date_to] window —
    // the same range-overlap shape already used elsewhere in this
    // project for "was this active during this period" checks.
    if let Some(date_to) = &filter.date_to {
        conditions.push("cs.start_date <= ?".to_string());
        params.push(Box::new(date_to.clone()));
    }
    if let Some(date_from) = &filter.date_from {
        conditions.push("cs.end_date >= ?".to_string());
        params.push(Box::new(date_from.clone()));
    }

    (conditions, params)
}

fn where_clause(conditions: &[String]) -> String {
    if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    }
}

/// The one subscription-level aggregate shared by the Subscription
/// Report's own summary and the Payment Report's own "current
/// expected/remaining/paid-status" half — see
/// `models/subscription_payment_report.rs`'s own top-of-file note.
pub(crate) fn get_subscription_report_summary(
    conn: &Connection,
    filter: &SubscriptionReportFilter,
) -> rusqlite::Result<SubscriptionReportSummary> {
    let (conditions, params) = build_subscription_conditions(filter);
    let where_sql = where_clause(&conditions);

    let sql = format!(
        "SELECT
            COUNT(*),
            COALESCE(SUM(CASE WHEN cs.status = 'ACTIVE' AND date(cs.start_date) <= date('now') AND date(cs.end_date) >= date('now') THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN cs.status = 'ACTIVE' AND date(cs.end_date) < date('now') THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN cs.status = 'ACTIVE' AND date(cs.start_date) > date('now') THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN cs.status = 'CANCELLED' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN sp.day_type = 'HALF_DAY' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN sp.day_type = 'FULL_DAY' THEN 1 ELSE 0 END), 0),
            COUNT(DISTINCT cs.child_id),
            COALESCE(SUM(cs.amount_paid), 0),
            COALESCE(SUM(cs.paid_amount), 0),
            COALESCE(SUM(cs.remaining_amount), 0),
            COALESCE(SUM(CASE WHEN cs.payment_status = 'PAID' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN cs.payment_status = 'PARTIAL' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN cs.payment_status = 'UNPAID' THEN 1 ELSE 0 END), 0)
         {SUBSCRIPTION_BASE_QUERY} {where_sql}"
    );

    conn.query_row(&sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
        Ok(SubscriptionReportSummary {
            total_subscriptions: row.get(0)?,
            active: row.get(1)?,
            expired: row.get(2)?,
            upcoming: row.get(3)?,
            cancelled: row.get(4)?,
            half_day: row.get(5)?,
            full_day: row.get(6)?,
            distinct_children: row.get(7)?,
            total_expected_amount: row.get(8)?,
            total_paid_amount: row.get(9)?,
            total_remaining_amount: row.get(10)?,
            paid_count: row.get(11)?,
            partial_count: row.get(12)?,
            unpaid_count: row.get(13)?,
        })
    })
}

/// Already-validated listing parameters for `list_subscription_report`.
pub(crate) struct SubscriptionReportListFilter {
    pub filter: SubscriptionReportFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// One page of `child_subscriptions` rows matching `filter`, plus the
/// total matching count — same two-query shape as every other
/// `list_*` function in this project.
pub(crate) fn list_subscription_report(
    conn: &Connection,
    filter: &SubscriptionReportListFilter,
) -> rusqlite::Result<(Vec<SubscriptionReportRow>, i64)> {
    let (conditions, mut params) = build_subscription_conditions(&filter.filter);
    let where_sql = where_clause(&conditions);

    let count_sql = format!("SELECT COUNT(*) {SUBSCRIPTION_BASE_QUERY} {where_sql}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {SUBSCRIPTION_ROW_SELECT_COLUMNS} {SUBSCRIPTION_BASE_QUERY} {where_sql} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_subscription_report_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

// --- Payment Report ---

/// `ft.source_type = 'CHILD_SUBSCRIPTION'` lives in the `JOIN`
/// condition itself (not a separate `WHERE`) so a transaction of any
/// other `source_type` can never spuriously join to an unrelated
/// `child_subscriptions` row that happens to share the same numeric
/// `source_id` — the join is only ever valid for the one source type
/// it actually means.
const PAYMENT_BASE_QUERY: &str = "
    FROM financial_transactions ft
    JOIN child_subscriptions cs ON cs.id = ft.source_id AND ft.source_type = 'CHILD_SUBSCRIPTION'
    JOIN children c ON c.id = cs.child_id
    JOIN subscription_plans sp ON sp.id = cs.subscription_id
    LEFT JOIN classes cls ON cls.id = c.class_id
";

const PAYMENT_ROW_SELECT_COLUMNS: &str = "ft.id, ft.entry_date, ft.amount, ft.payment_method, ft.notes, \
     cs.id, cs.child_id, c.first_name, c.last_name, c.registration_number, c.class_id, cls.name, \
     cs.subscription_id, sp.title, sp.day_type, cs.amount_paid, cs.remaining_amount, cs.payment_status";

const PAYMENT_SORT_COLUMNS: &[(&str, &str)] = &[
    ("entry_date", "ft.entry_date"),
    ("amount", "ft.amount"),
    ("created_at", "ft.created_at"),
];

pub(crate) fn resolve_payment_sort_column(name: &str) -> Option<&'static str> {
    PAYMENT_SORT_COLUMNS.iter().find(|(field, _)| *field == name).map(|(_, column)| *column)
}

fn map_row_to_payment_report_row(row: &Row) -> rusqlite::Result<PaymentReportRow> {
    Ok(PaymentReportRow {
        transaction_id: row.get(0)?,
        entry_date: row.get(1)?,
        transaction_amount: row.get(2)?,
        payment_method: row.get(3)?,
        notes: row.get(4)?,
        child_subscription_id: row.get(5)?,
        child_id: row.get(6)?,
        child_first_name: row.get(7)?,
        child_last_name: row.get(8)?,
        registration_number: row.get(9)?,
        class_id: row.get(10)?,
        class_name: row.get(11)?,
        subscription_plan_id: row.get(12)?,
        plan_title: row.get(13)?,
        day_type: row.get(14)?,
        expected_amount: row.get(15)?,
        remaining_amount: row.get(16)?,
        payment_status: row.get(17)?,
    })
}

/// Already-validated filters for the Payment Report's own
/// *transaction-level* queries — `date_from`/`date_to` bind to
/// `financial_transactions.entry_date` (never a subscription's own
/// `start_date`/`end_date`), per this phase's own explicit "payment
/// reports use transaction dates" rule. `class_id`/`subscription_plan_id`/
/// `day_type`/`child_id` are resolved through the linked subscription
/// exactly like `SubscriptionReportFilter` does; `payment_status` here
/// filters by the linked subscription's *current* status (which
/// transactions show), and `payment_method` filters the transaction
/// row's own method — two different tables, both legitimately named
/// "status"/"method" filters in the UI.
#[derive(Debug, Default)]
pub(crate) struct PaymentTransactionFilter {
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<DayType>,
    pub payment_status: Option<PaymentStatus>,
    pub payment_method: Option<PaymentMethod>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

fn build_payment_conditions(filter: &PaymentTransactionFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(class_id) = filter.class_id {
        conditions.push("c.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(subscription_plan_id) = filter.subscription_plan_id {
        conditions.push("cs.subscription_id = ?".to_string());
        params.push(Box::new(subscription_plan_id));
    }

    if let Some(day_type) = filter.day_type {
        conditions.push("sp.day_type = ?".to_string());
        params.push(Box::new(day_type));
    }

    if let Some(payment_status) = filter.payment_status {
        conditions.push("cs.payment_status = ?".to_string());
        params.push(Box::new(payment_status));
    }

    if let Some(payment_method) = filter.payment_method {
        conditions.push("ft.payment_method = ?".to_string());
        params.push(Box::new(payment_method));
    }

    if let Some(child_id) = filter.child_id {
        conditions.push("cs.child_id = ?".to_string());
        params.push(Box::new(child_id));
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

/// The *transaction-level* half of the Payment Report's summary —
/// `COUNT`/`SUM` over matching `financial_transactions` rows, each row
/// counted exactly once (never double-counted, even when the same
/// subscription has multiple payment rows in range).
pub(crate) fn get_payment_transaction_summary(
    conn: &Connection,
    filter: &PaymentTransactionFilter,
) -> rusqlite::Result<(i64, f64)> {
    let (conditions, params) = build_payment_conditions(filter);
    let where_sql = where_clause(&conditions);

    let sql = format!("SELECT COUNT(*), COALESCE(SUM(ft.amount), 0) {PAYMENT_BASE_QUERY} {where_sql}");

    conn.query_row(&sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
}

/// Already-validated listing parameters for `list_payment_report`.
pub(crate) struct PaymentReportListFilter {
    pub filter: PaymentTransactionFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// One page of `financial_transactions` rows matching `filter`
/// (always `source_type = 'CHILD_SUBSCRIPTION'`), plus the total
/// matching count.
pub(crate) fn list_payment_report(
    conn: &Connection,
    filter: &PaymentReportListFilter,
) -> rusqlite::Result<(Vec<PaymentReportRow>, i64)> {
    let (conditions, mut params) = build_payment_conditions(&filter.filter);
    let where_sql = where_clause(&conditions);

    let count_sql = format!("SELECT COUNT(*) {PAYMENT_BASE_QUERY} {where_sql}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {PAYMENT_ROW_SELECT_COLUMNS} {PAYMENT_BASE_QUERY} {where_sql} ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_payment_report_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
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

    fn create_subscription(
        conn: &Connection,
        child_id: i64,
        plan_id: i64,
        start_date: &str,
        end_date: &str,
        amount_paid: Option<f64>,
        status: ChildSubscriptionStatus,
    ) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: start_date.to_string(),
                end_date: end_date.to_string(),
                amount_paid,
                status,
            },
        )
        .unwrap()
        .id
    }

    fn register_payment(conn: &mut Connection, child_subscription_id: i64, amount: f64, entry_date: &str, payment_method: Option<PaymentMethod>) {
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
                payment_method,
                notes: None,
                new_paid_amount: new_paid,
                new_remaining_amount: new_remaining,
                new_payment_status: new_status,
            },
        )
        .unwrap();
    }

    #[test]
    fn get_subscription_report_summary_counts_lifecycle_tiers_without_merging_cancelled() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let active_child = create_test_child(&mut conn, "Doe", None);
        create_subscription(&conn, active_child, plan_id, "2000-01-01", "2099-12-31", Some(10000.0), ChildSubscriptionStatus::Active);
        let expired_child = create_test_child(&mut conn, "Kadi", None);
        create_subscription(&conn, expired_child, plan_id, "2000-01-01", "2000-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        let upcoming_child = create_test_child(&mut conn, "Ben", None);
        create_subscription(&conn, upcoming_child, plan_id, "2099-01-01", "2099-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        let cancelled_child = create_test_child(&mut conn, "Zed", None);
        create_subscription(&conn, cancelled_child, plan_id, "2000-01-01", "2099-12-31", Some(10000.0), ChildSubscriptionStatus::Cancelled);

        let summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter::default()).unwrap();

        assert_eq!(summary.total_subscriptions, 4);
        assert_eq!(summary.active, 1);
        assert_eq!(summary.expired, 1);
        assert_eq!(summary.upcoming, 1);
        assert_eq!(summary.cancelled, 1, "cancelled must be its own count, never merged into expired");
        assert_eq!(summary.distinct_children, 4);
    }

    #[test]
    fn get_subscription_report_summary_day_type_breakdown() {
        let mut conn = setup_db();
        let half_day_plan = create_test_plan(&conn, DayType::HalfDay, 5000.0);
        let full_day_plan = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_a = create_test_child(&mut conn, "Doe", None);
        create_subscription(&conn, child_a, half_day_plan, "2026-01-01", "2026-01-31", Some(5000.0), ChildSubscriptionStatus::Active);
        let child_b = create_test_child(&mut conn, "Kadi", None);
        create_subscription(&conn, child_b, full_day_plan, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);

        let summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter::default()).unwrap();

        assert_eq!(summary.half_day, 1);
        assert_eq!(summary.full_day, 1);
    }

    #[test]
    fn get_subscription_report_summary_class_filter_uses_current_class() {
        let mut conn = setup_db();
        let class_a = create_test_class(&conn);
        let class_b = create_test_class(&conn);
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_in_a = create_test_child(&mut conn, "Doe", Some(class_a));
        create_subscription(&conn, child_in_a, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        let child_in_b = create_test_child(&mut conn, "Kadi", Some(class_b));
        create_subscription(&conn, child_in_b, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);

        let summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter { class_id: Some(class_a), ..Default::default() }).unwrap();

        assert_eq!(summary.total_subscriptions, 1);
    }

    #[test]
    fn get_subscription_report_summary_plan_filter() {
        let mut conn = setup_db();
        let plan_a = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let plan_b = create_test_plan(&conn, DayType::FullDay, 8000.0);
        let child_a = create_test_child(&mut conn, "Doe", None);
        create_subscription(&conn, child_a, plan_a, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        let child_b = create_test_child(&mut conn, "Kadi", None);
        create_subscription(&conn, child_b, plan_b, "2026-01-01", "2026-01-31", Some(8000.0), ChildSubscriptionStatus::Active);

        let summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter { subscription_plan_id: Some(plan_a), ..Default::default() }).unwrap();

        assert_eq!(summary.total_subscriptions, 1);
        assert_eq!(summary.total_expected_amount, 10000.0);
    }

    #[test]
    fn get_subscription_report_summary_date_overlap_is_inclusive() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);

        let overlapping = get_subscription_report_summary(
            &conn,
            &SubscriptionReportFilter { date_from: Some("2026-01-31".to_string()), date_to: Some("2026-02-15".to_string()), ..Default::default() },
        )
        .unwrap();
        assert_eq!(overlapping.total_subscriptions, 1, "end_date is the inclusive boundary of the overlap");

        let non_overlapping = get_subscription_report_summary(
            &conn,
            &SubscriptionReportFilter { date_from: Some("2026-02-01".to_string()), date_to: Some("2026-02-15".to_string()), ..Default::default() },
        )
        .unwrap();
        assert_eq!(non_overlapping.total_subscriptions, 0);
    }

    #[test]
    fn get_subscription_report_summary_payment_status_filter() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_a = create_test_child(&mut conn, "Doe", None);
        let sub_a = create_subscription(&conn, child_a, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_a, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));
        let child_b = create_test_child(&mut conn, "Kadi", None);
        create_subscription(&conn, child_b, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);

        let paid = get_subscription_report_summary(&conn, &SubscriptionReportFilter { payment_status: Some(PaymentStatus::Paid), ..Default::default() }).unwrap();
        assert_eq!(paid.total_subscriptions, 1);

        let unpaid = get_subscription_report_summary(&conn, &SubscriptionReportFilter { payment_status: Some(PaymentStatus::Unpaid), ..Default::default() }).unwrap();
        assert_eq!(unpaid.total_subscriptions, 1);
    }

    #[test]
    fn list_subscription_report_pagination_is_correct() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        for i in 0..5 {
            let child_id = create_test_child(&mut conn, &format!("Child{i}"), None);
            create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        }

        let (rows, total) = list_subscription_report(
            &conn,
            &SubscriptionReportListFilter { filter: SubscriptionReportFilter::default(), sort_column: "cs.start_date", sort_direction: "ASC", page: 2, page_size: 2 },
        )
        .unwrap();

        assert_eq!(total, 5);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn multiple_partial_payments_for_the_same_subscription_are_not_double_counted() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        // Subscription-level: counted exactly once (1 subscription), not twice for its 2 payments.
        let subscription_summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter::default()).unwrap();
        assert_eq!(subscription_summary.total_subscriptions, 1);
        assert_eq!(subscription_summary.total_paid_amount, 10000.0);
        assert_eq!(subscription_summary.paid_count, 1);

        // Transaction-level: both real payment events are counted, correctly, as 2 separate transactions.
        let (transaction_count, total_collected) = get_payment_transaction_summary(&conn, &PaymentTransactionFilter::default()).unwrap();
        assert_eq!(transaction_count, 2);
        assert_eq!(total_collected, 10000.0);
    }

    #[test]
    fn payment_transaction_summary_filters_by_entry_date_range_inclusively() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-01", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-31", Some(PaymentMethod::Card));

        let (count, total) = get_payment_transaction_summary(
            &conn,
            &PaymentTransactionFilter { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-31".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(count, 2, "both boundary dates must be included");
        assert_eq!(total, 10000.0);
    }

    #[test]
    fn payment_transaction_summary_filters_by_payment_method() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        let (cash_count, cash_total) = get_payment_transaction_summary(&conn, &PaymentTransactionFilter { payment_method: Some(PaymentMethod::Cash), ..Default::default() }).unwrap();
        assert_eq!(cash_count, 1);
        assert_eq!(cash_total, 4000.0);
    }

    #[test]
    fn payment_transaction_summary_filters_by_day_type() {
        let mut conn = setup_db();
        let half_day_plan = create_test_plan(&conn, DayType::HalfDay, 5000.0);
        let full_day_plan = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_a = create_test_child(&mut conn, "Doe", None);
        let sub_a = create_subscription(&conn, child_a, half_day_plan, "2026-01-01", "2026-01-31", Some(5000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_a, 5000.0, "2026-01-05", Some(PaymentMethod::Cash));
        let child_b = create_test_child(&mut conn, "Kadi", None);
        let sub_b = create_subscription(&conn, child_b, full_day_plan, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_b, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));

        let (half_day_count, _) = get_payment_transaction_summary(&conn, &PaymentTransactionFilter { day_type: Some(DayType::HalfDay), ..Default::default() }).unwrap();
        assert_eq!(half_day_count, 1);
    }

    #[test]
    fn payment_transaction_summary_combined_filters() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", Some(class_id));
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-10-01", "2026-10-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_id, 10000.0, "2026-10-15", Some(PaymentMethod::Cash));

        let (count, total) = get_payment_transaction_summary(
            &conn,
            &PaymentTransactionFilter {
                class_id: Some(class_id),
                subscription_plan_id: Some(plan_id),
                day_type: Some(DayType::FullDay),
                payment_method: Some(PaymentMethod::Cash),
                date_from: Some("2026-10-01".to_string()),
                date_to: Some("2026-10-31".to_string()),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(count, 1);
        assert_eq!(total, 10000.0);
    }

    #[test]
    fn list_payment_report_only_includes_child_subscription_transactions() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0), ChildSubscriptionStatus::Active);
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));
        // An unrelated OTHER-source transaction (inserted directly, there
        // being no "create a generic expense" command yet) must never
        // appear in this report — the `JOIN ... AND ft.source_type =
        // 'CHILD_SUBSCRIPTION'` condition is what this test proves.
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('EXPENSE', 500.0, '2026-01-05', 'OTHER', '2026-01-05T00:00:00Z', '2026-01-05T00:00:00Z')",
            [],
        )
        .unwrap();

        let (rows, total) = list_payment_report(
            &conn,
            &PaymentReportListFilter { filter: PaymentTransactionFilter::default(), sort_column: "ft.entry_date", sort_direction: "ASC", page: 1, page_size: 25 },
        )
        .unwrap();

        assert_eq!(total, 1);
        assert_eq!(rows[0].child_id, child_id);
    }

    #[test]
    fn list_payment_report_pagination_is_correct() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 50000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(50000.0), ChildSubscriptionStatus::Active);
        for day in 1..=5 {
            register_payment(&mut conn, sub_id, 1000.0, &format!("2026-01-{day:02}"), Some(PaymentMethod::Cash));
        }

        let (rows, total) = list_payment_report(
            &conn,
            &PaymentReportListFilter { filter: PaymentTransactionFilter::default(), sort_column: "ft.entry_date", sort_direction: "ASC", page: 2, page_size: 2 },
        )
        .unwrap();

        assert_eq!(total, 5);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].entry_date, "2026-01-03");
    }

    #[test]
    fn empty_filters_return_a_valid_zero_summary() {
        let conn = setup_db();

        let subscription_summary = get_subscription_report_summary(&conn, &SubscriptionReportFilter { child_id: Some(999), ..Default::default() }).unwrap();
        assert_eq!(subscription_summary.total_subscriptions, 0);
        assert_eq!(subscription_summary.total_expected_amount, 0.0);

        let (count, total) = get_payment_transaction_summary(&conn, &PaymentTransactionFilter { child_id: Some(999), ..Default::default() }).unwrap();
        assert_eq!(count, 0);
        assert_eq!(total, 0.0);
    }

    #[test]
    fn resolve_sort_columns_reject_unknown_fields() {
        assert_eq!(resolve_subscription_sort_column("start_date"), Some("cs.start_date"));
        assert_eq!(resolve_subscription_sort_column("id; DROP TABLE child_subscriptions"), None);
        assert_eq!(resolve_payment_sort_column("entry_date"), Some("ft.entry_date"));
        assert_eq!(resolve_payment_sort_column("id; DROP TABLE financial_transactions"), None);
    }
}
