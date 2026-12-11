//! Repository layer for Financial Analytics (Phase 12.3) — read-only
//! aggregation over the existing `financial_transactions` table.
//! Deliberately a separate file from `financial_transaction_repository.rs`
//! (already 800+ lines, owning the full mutation surface), the same
//! "mutation vs. read-only analytics stay in separate files"
//! architecture `attendance_report_repository.rs`/
//! `subscription_payment_report_repository.rs` already established in
//! Phases 12.1/12.2. No new table, no new migration, no new index:
//! every value here is aggregated live, and the existing
//! `idx_financial_transactions_entry_date`/`idx_financial_transactions_type`/
//! `idx_financial_transactions_source`/`idx_financial_transactions_category_id`
//! (migration 0011) were inspected and confirmed sufficient for this
//! project's realistic data volume (one crèche's own multi-year
//! history), even on the target mechanical-HDD hardware.
//!
//! **All-transactions join shape**: every query below `LEFT JOIN`s
//! `financial_transactions` into `child_subscriptions`/`children`/
//! `subscription_plans`/`classes` (never an inner join, unlike Phase
//! 12.2's `PAYMENT_BASE_QUERY`) — an `EMPLOYEE_PAYMENT`/`OTHER` row
//! simply joins to `NULL` on every subscription-derived column, and is
//! still correctly included in revenue/expense totals. `ft.source_type
//! = 'CHILD_SUBSCRIPTION'` still lives inside the `JOIN ... ON` clause
//! itself (not a separate `WHERE`), for the exact same cross
//! -source-type join-safety reason Phase 12.2 already documented.
//!
//! **Trend chart aggregation**: `get_financial_trend` fills every
//! bucket in the requested range (daily/weekly/monthly) with a real
//! row, even when it has zero matching transactions, using a
//! `WITH RECURSIVE` date/week/month series generated entirely inside
//! SQLite and `LEFT JOIN`ed against a pre-filtered `matched` CTE — one
//! query, zero N+1, zero per-point IPC calls, exactly the "aggregate
//! in SQLite, send only small datasets to React" requirement. Weeks
//! use the project's own Monday→Sunday convention
//! (`period-presets.ts::weekRangeContaining`'s same day-of-week
//! arithmetic, mirrored here in SQL); months use SQLite's own
//! `'start of month'` modifier.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::financial_report::{
    ClassRevenueBucket, FinancialReportRow, FinancialReportSummary, FinancialTrendPoint, PaymentMethodRevenueBucket, TrendGranularity,
};
use crate::models::financial_transaction::{PaymentMethod, TransactionType};
use crate::models::subscription_plan::DayType;

/// Every report query joins through this same shape — an
/// `EMPLOYEE_PAYMENT`/`OTHER` transaction has `NULL` for every column
/// past `ft`, and is still included (never filtered out) unless a
/// class/plan/day_type/child filter is actively applied, at which
/// point it can never match a `NULL` and is naturally excluded — see
/// this file's own top-of-file note.
const BASE_JOINS: &str = "
    LEFT JOIN child_subscriptions cs ON cs.id = ft.source_id AND ft.source_type = 'CHILD_SUBSCRIPTION'
    LEFT JOIN children c ON c.id = cs.child_id
    LEFT JOIN subscription_plans sp ON sp.id = cs.subscription_id
";

/// Already-validated filters shared by every function in this file.
/// `date_from`/`date_to` bind to `financial_transactions.entry_date`
/// — this report never has any other date to confuse it with.
#[derive(Debug, Default, Clone)]
pub(crate) struct FinancialReportFilter {
    pub transaction_type: Option<TransactionType>,
    pub category_id: Option<i64>,
    pub payment_method: Option<PaymentMethod>,
    pub class_id: Option<i64>,
    pub subscription_plan_id: Option<i64>,
    pub day_type: Option<DayType>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// Every non-date condition — shared as-is by the trend/composition
/// queries (which apply their own date bounds separately, via a CTE
/// range or an explicit pair of conditions) and extended with the date
/// bounds by `build_conditions` for the summary/list queries.
fn build_non_date_conditions(filter: &FinancialReportFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    // A CANCELLED charge (Phase 18) is retained for audit/history but
    // never counted in any report total, trend, breakdown or list —
    // unconditional, not filter-driven, so no report path can forget it.
    // Every pre-existing row is 'ACTIVE' (migration 0019's default).
    let mut conditions: Vec<String> = vec!["ft.status = 'ACTIVE'".to_string()];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(transaction_type) = filter.transaction_type {
        conditions.push("ft.type = ?".to_string());
        params.push(Box::new(transaction_type));
    }

    if let Some(category_id) = filter.category_id {
        conditions.push("ft.category_id = ?".to_string());
        params.push(Box::new(category_id));
    }

    if let Some(payment_method) = filter.payment_method {
        conditions.push("ft.payment_method = ?".to_string());
        params.push(Box::new(payment_method));
    }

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

    if let Some(child_id) = filter.child_id {
        conditions.push("cs.child_id = ?".to_string());
        params.push(Box::new(child_id));
    }

    (conditions, params)
}

fn build_conditions(filter: &FinancialReportFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let (mut conditions, mut params) = build_non_date_conditions(filter);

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

fn where_clause(conditions: &[String]) -> String {
    if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    }
}

// --- Summary ---

/// The core financial summary — see `FinancialReportSummary`'s own
/// doc comment for the exact accounting formula.
pub(crate) fn get_financial_report_summary(conn: &Connection, filter: &FinancialReportFilter) -> rusqlite::Result<FinancialReportSummary> {
    let (conditions, params) = build_conditions(filter);
    let where_sql = where_clause(&conditions);

    let sql = format!(
        "SELECT
            COALESCE(SUM(CASE WHEN ft.type = 'REVENUE' THEN ft.amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ft.type = 'EXPENSE' THEN ft.amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ft.type = 'REVENUE' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ft.type = 'EXPENSE' THEN 1 ELSE 0 END), 0)
         FROM financial_transactions ft {BASE_JOINS} {where_sql}"
    );

    let (total_revenue, total_expenses, revenue_transaction_count, expense_transaction_count): (f64, f64, i64, i64) = conn.query_row(
        &sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;

    let average_revenue_transaction = if revenue_transaction_count > 0 { total_revenue / revenue_transaction_count as f64 } else { 0.0 };
    let average_expense_transaction = if expense_transaction_count > 0 { total_expenses / expense_transaction_count as f64 } else { 0.0 };

    Ok(FinancialReportSummary {
        total_revenue,
        total_expenses,
        net_balance: total_revenue - total_expenses,
        revenue_transaction_count,
        expense_transaction_count,
        total_transaction_count: revenue_transaction_count + expense_transaction_count,
        average_revenue_transaction,
        average_expense_transaction,
    })
}

// --- Detail list ---

const LIST_SELECT_COLUMNS: &str = "ft.id, ft.entry_date, ft.type, ft.category_id, fc.name, ft.amount, ft.payment_method, ft.source_type, \
     c.id, c.first_name, c.last_name, c.class_id, cls.name, cs.subscription_id, sp.title, sp.day_type, ft.notes";

const LIST_JOINS: &str = "
    LEFT JOIN financial_categories fc ON fc.id = ft.category_id
    LEFT JOIN child_subscriptions cs ON cs.id = ft.source_id AND ft.source_type = 'CHILD_SUBSCRIPTION'
    LEFT JOIN children c ON c.id = cs.child_id
    LEFT JOIN subscription_plans sp ON sp.id = cs.subscription_id
    LEFT JOIN classes cls ON cls.id = c.class_id
";

/// Columns allowed in `ORDER BY` for `list_financial_report` — same
/// whitelist values as `financial_transaction_repository::ALLOWED_SORT_COLUMNS`
/// (that file is off-limits to modify this phase, so re-declared here
/// per this project's own "duplicate small helpers across a protected
/// boundary" convention).
const LIST_SORT_COLUMNS: &[(&str, &str)] = &[
    ("entry_date", "ft.entry_date"),
    ("amount", "ft.amount"),
    ("type", "ft.type"),
    ("created_at", "ft.created_at"),
];

pub(crate) fn resolve_financial_report_sort_column(name: &str) -> Option<&'static str> {
    LIST_SORT_COLUMNS.iter().find(|(field, _)| *field == name).map(|(_, column)| *column)
}

fn map_row_to_financial_report_row(row: &Row) -> rusqlite::Result<FinancialReportRow> {
    Ok(FinancialReportRow {
        transaction_id: row.get(0)?,
        entry_date: row.get(1)?,
        transaction_type: row.get(2)?,
        category_id: row.get(3)?,
        category_name: row.get(4)?,
        amount: row.get(5)?,
        payment_method: row.get(6)?,
        source_type: row.get(7)?,
        child_id: row.get(8)?,
        child_first_name: row.get(9)?,
        child_last_name: row.get(10)?,
        class_id: row.get(11)?,
        class_name: row.get(12)?,
        subscription_plan_id: row.get(13)?,
        plan_title: row.get(14)?,
        day_type: row.get(15)?,
        notes: row.get(16)?,
    })
}

pub(crate) struct FinancialReportListFilter {
    pub filter: FinancialReportFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// One page of `financial_transactions` rows matching `filter`
/// (every `source_type`), plus the total matching count — same
/// two-query shape as every other `list_*` function in this project.
pub(crate) fn list_financial_report(conn: &Connection, filter: &FinancialReportListFilter) -> rusqlite::Result<(Vec<FinancialReportRow>, i64)> {
    let (conditions, mut params) = build_conditions(&filter.filter);
    let where_sql = where_clause(&conditions);

    let count_sql = format!("SELECT COUNT(*) FROM financial_transactions ft {BASE_JOINS} {where_sql}");
    let total_items: i64 =
        conn.query_row(&count_sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| row.get(0))?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {LIST_SELECT_COLUMNS} FROM financial_transactions ft {LIST_JOINS} {where_sql} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_financial_report_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

// --- Trend chart ---

/// Inclusive day span between two ISO dates, via SQLite's own
/// `julianday` — the same "ask SQLite, not a Rust date crate" rule
/// this project follows everywhere else (rule 32).
pub(crate) fn inclusive_day_span(conn: &Connection, date_from: &str, date_to: &str) -> rusqlite::Result<i64> {
    conn.query_row("SELECT CAST(julianday(?) - julianday(?) AS INTEGER) + 1", [date_to, date_from], |row| row.get(0))
}

/// `matched` is the shared CTE every trend/composition query builds on:
/// every `financial_transactions` row in `[date_from, date_to]`
/// matching every *other* filter, already joined through to its
/// optional child/class/plan. Composed once here so the three
/// granularities (and the two composition breakdowns) never duplicate
/// this join shape with slightly different drift.
fn matched_cte(filter: &FinancialReportFilter, date_from: &str, date_to: &str) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
    let (mut conditions, mut params) = build_non_date_conditions(filter);
    conditions.push("ft.entry_date >= ?".to_string());
    conditions.push("ft.entry_date <= ?".to_string());
    params.push(Box::new(date_from.to_string()));
    params.push(Box::new(date_to.to_string()));
    let where_sql = where_clause(&conditions);

    let cte = format!(
        "SELECT ft.entry_date AS entry_date, ft.type AS type, ft.amount AS amount, ft.payment_method AS payment_method, \
         c.class_id AS class_id \
         FROM financial_transactions ft {BASE_JOINS} {where_sql}"
    );
    (cte, params)
}

fn map_row_to_trend_point(row: &Row) -> rusqlite::Result<FinancialTrendPoint> {
    Ok(FinancialTrendPoint { period_label: row.get(0)?, revenue: row.get(1)?, expenses: row.get(2)? })
}

/// Daily series: one row per calendar day in `[date_from, date_to]`,
/// zero-filled where no transaction matched.
fn get_daily_trend(conn: &Connection, filter: &FinancialReportFilter, date_from: &str, date_to: &str) -> rusqlite::Result<Vec<FinancialTrendPoint>> {
    let (matched_sql, matched_params) = matched_cte(filter, date_from, date_to);

    let sql = format!(
        "WITH RECURSIVE days(d) AS (
            SELECT date(?)
            UNION ALL
            SELECT date(d, '+1 day') FROM days WHERE d < date(?)
         ),
         matched AS ({matched_sql})
         SELECT days.d,
             COALESCE(SUM(CASE WHEN matched.type = 'REVENUE' THEN matched.amount ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN matched.type = 'EXPENSE' THEN matched.amount ELSE 0 END), 0)
         FROM days
         LEFT JOIN matched ON matched.entry_date = days.d
         GROUP BY days.d
         ORDER BY days.d"
    );

    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(date_from.to_string()), Box::new(date_to.to_string())];
    params.extend(matched_params);

    let mut statement = conn.prepare(&sql)?;
    let points = statement.query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_trend_point)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(points)
}

/// Weekly series: one row per Monday-starting week overlapping
/// `[date_from, date_to]`. Monday-of-week is computed as
/// `date(x, '-' || ((strftime('%w', x) + 6) % 7) || ' days')` —
/// `strftime('%w', x)` is 0 (Sunday)..6 (Saturday); `(%w + 6) % 7`
/// rewrites that into "days since Monday" (0 for Monday, 6 for
/// Sunday), the same arithmetic `period-presets.ts::weekRangeContaining`
/// already uses in JS.
fn get_weekly_trend(conn: &Connection, filter: &FinancialReportFilter, date_from: &str, date_to: &str) -> rusqlite::Result<Vec<FinancialTrendPoint>> {
    let (matched_sql, matched_params) = matched_cte(filter, date_from, date_to);

    const MONDAY_OF: &str = "date(?, '-' || ((strftime('%w', ?) + 6) % 7) || ' days')";

    let sql = format!(
        "WITH RECURSIVE weeks(w) AS (
            SELECT {MONDAY_OF}
            UNION ALL
            SELECT date(w, '+7 days') FROM weeks WHERE w < {MONDAY_OF}
         ),
         matched AS ({matched_sql})
         SELECT weeks.w,
             COALESCE(SUM(CASE WHEN matched.type = 'REVENUE' THEN matched.amount ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN matched.type = 'EXPENSE' THEN matched.amount ELSE 0 END), 0)
         FROM weeks
         LEFT JOIN matched ON date(matched.entry_date, '-' || ((strftime('%w', matched.entry_date) + 6) % 7) || ' days') = weeks.w
         GROUP BY weeks.w
         ORDER BY weeks.w"
    );

    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![
        Box::new(date_from.to_string()),
        Box::new(date_from.to_string()),
        Box::new(date_to.to_string()),
        Box::new(date_to.to_string()),
    ];
    params.extend(matched_params);

    let mut statement = conn.prepare(&sql)?;
    let points = statement.query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_trend_point)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(points)
}

/// Monthly series: one row per calendar month overlapping
/// `[date_from, date_to]`, via SQLite's own `'start of month'`
/// modifier — simpler than hand-rolled arithmetic since SQLite already
/// has it.
fn get_monthly_trend(conn: &Connection, filter: &FinancialReportFilter, date_from: &str, date_to: &str) -> rusqlite::Result<Vec<FinancialTrendPoint>> {
    let (matched_sql, matched_params) = matched_cte(filter, date_from, date_to);

    let sql = format!(
        "WITH RECURSIVE months(m) AS (
            SELECT date(?, 'start of month')
            UNION ALL
            SELECT date(m, '+1 month') FROM months WHERE m < date(?, 'start of month')
         ),
         matched AS ({matched_sql})
         SELECT strftime('%Y-%m', months.m),
             COALESCE(SUM(CASE WHEN matched.type = 'REVENUE' THEN matched.amount ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN matched.type = 'EXPENSE' THEN matched.amount ELSE 0 END), 0)
         FROM months
         LEFT JOIN matched ON date(matched.entry_date, 'start of month') = months.m
         GROUP BY months.m
         ORDER BY months.m"
    );

    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(date_from.to_string()), Box::new(date_to.to_string())];
    params.extend(matched_params);

    let mut statement = conn.prepare(&sql)?;
    let points = statement.query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_trend_point)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(points)
}

/// Dispatches to the daily/weekly/monthly series builder for
/// `granularity` — the one place all three are assembled, so a future
/// caller never has to know which private function to call.
pub(crate) fn get_financial_trend(
    conn: &Connection,
    filter: &FinancialReportFilter,
    date_from: &str,
    date_to: &str,
    granularity: TrendGranularity,
) -> rusqlite::Result<Vec<FinancialTrendPoint>> {
    match granularity {
        TrendGranularity::Daily => get_daily_trend(conn, filter, date_from, date_to),
        TrendGranularity::Weekly => get_weekly_trend(conn, filter, date_from, date_to),
        TrendGranularity::Monthly => get_monthly_trend(conn, filter, date_from, date_to),
    }
}

// --- Composition breakdowns ---

/// "Revenue by payment method" — `REVENUE` transactions only (an
/// expense has no meaningful "collection method" in this project's
/// domain). Ordered by revenue descending so the chart's largest
/// contributor is always first.
pub(crate) fn get_revenue_by_payment_method(conn: &Connection, filter: &FinancialReportFilter) -> rusqlite::Result<Vec<PaymentMethodRevenueBucket>> {
    let (mut conditions, params) = build_conditions(filter);
    conditions.push("ft.type = 'REVENUE'".to_string());
    let where_sql = where_clause(&conditions);

    let sql = format!(
        "SELECT ft.payment_method, COALESCE(SUM(ft.amount), 0), COUNT(*)
         FROM financial_transactions ft {BASE_JOINS} {where_sql}
         GROUP BY ft.payment_method
         ORDER BY SUM(ft.amount) DESC"
    );

    let mut statement = conn.prepare(&sql)?;
    let buckets = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
            Ok(PaymentMethodRevenueBucket { payment_method: row.get(0)?, revenue: row.get(1)?, transaction_count: row.get(2)? })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(buckets)
}

/// "Revenue by class" — `REVENUE` transactions only, grouped by the
/// child's *current* class. See `ClassRevenueBucket`'s own doc comment
/// for why `class_id: None` covers two different real cases, both
/// folded into one "Non renseigné" bucket.
pub(crate) fn get_revenue_by_class(conn: &Connection, filter: &FinancialReportFilter) -> rusqlite::Result<Vec<ClassRevenueBucket>> {
    let (mut conditions, params) = build_conditions(filter);
    conditions.push("ft.type = 'REVENUE'".to_string());
    let where_sql = where_clause(&conditions);

    let sql = format!(
        "SELECT c.class_id, cls.name, COALESCE(SUM(ft.amount), 0)
         FROM financial_transactions ft {BASE_JOINS}
         LEFT JOIN classes cls ON cls.id = c.class_id
         {where_sql}
         GROUP BY c.class_id
         ORDER BY SUM(ft.amount) DESC"
    );

    let mut statement = conn.prepare(&sql)?;
    let buckets = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| {
            Ok(ClassRevenueBucket { class_id: row.get(0)?, class_name: row.get(1)?, revenue: row.get(2)? })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(buckets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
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
            &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() },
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
            &NewChildSubscription { child_id, subscription_id: plan_id, start_date: start_date.to_string(), end_date: end_date.to_string(), amount_paid, status: ChildSubscriptionStatus::Active },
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
        let new_status =
            if new_remaining <= 0.0 { crate::models::child_subscription::PaymentStatus::Paid } else { crate::models::child_subscription::PaymentStatus::Partial };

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

    fn insert_raw_expense(conn: &Connection, amount: f64, entry_date: &str, category_id: Option<i64>) {
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('EXPENSE', ?1, ?2, ?3, 'OTHER', ?3 || 'T00:00:00Z', ?3 || 'T00:00:00Z')",
            rusqlite::params![category_id, amount, entry_date],
        )
        .unwrap();
    }

    #[test]
    fn get_financial_report_summary_computes_revenue_expense_and_net_balance() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));
        insert_raw_expense(&conn, 3000.0, "2026-01-10", None);

        let summary = get_financial_report_summary(&conn, &FinancialReportFilter::default()).unwrap();

        assert_eq!(summary.total_revenue, 10000.0);
        assert_eq!(summary.total_expenses, 3000.0);
        assert_eq!(summary.net_balance, 7000.0, "net balance must be revenue minus expenses, never double-signed");
        assert_eq!(summary.revenue_transaction_count, 1);
        assert_eq!(summary.expense_transaction_count, 1);
        assert_eq!(summary.total_transaction_count, 2);
        assert_eq!(summary.average_revenue_transaction, 10000.0);
        assert_eq!(summary.average_expense_transaction, 3000.0);
    }

    #[test]
    fn get_financial_report_summary_filters_by_exact_date() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        let summary = get_financial_report_summary(
            &conn,
            &FinancialReportFilter { date_from: Some("2026-01-05".to_string()), date_to: Some("2026-01-05".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.total_revenue, 4000.0);
        assert_eq!(summary.revenue_transaction_count, 1);
    }

    #[test]
    fn get_financial_report_summary_date_range_is_inclusive_on_both_boundaries() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-01", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-31", Some(PaymentMethod::Card));

        let summary = get_financial_report_summary(
            &conn,
            &FinancialReportFilter { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-31".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.revenue_transaction_count, 2, "both boundary dates must be included");
        assert_eq!(summary.total_revenue, 10000.0);
    }

    #[test]
    fn get_financial_report_summary_filters_by_payment_method() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        let summary = get_financial_report_summary(&conn, &FinancialReportFilter { payment_method: Some(PaymentMethod::Cash), ..Default::default() }).unwrap();

        assert_eq!(summary.total_revenue, 4000.0);
        assert_eq!(summary.revenue_transaction_count, 1);
    }

    #[test]
    fn get_financial_report_summary_filters_by_class_plan_and_day_type() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let half_day_plan = create_test_plan(&conn, DayType::HalfDay, 5000.0);
        let child_in_class = create_test_child(&mut conn, "Doe", Some(class_id));
        let sub_in_class = create_subscription(&conn, child_in_class, half_day_plan, "2026-01-01", "2026-01-31", Some(5000.0));
        register_payment(&mut conn, sub_in_class, 5000.0, "2026-01-05", Some(PaymentMethod::Cash));

        let full_day_plan = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let other_child = create_test_child(&mut conn, "Kadi", None);
        let other_sub = create_subscription(&conn, other_child, full_day_plan, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, other_sub, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));

        let by_class = get_financial_report_summary(&conn, &FinancialReportFilter { class_id: Some(class_id), ..Default::default() }).unwrap();
        assert_eq!(by_class.total_revenue, 5000.0);

        let by_plan = get_financial_report_summary(&conn, &FinancialReportFilter { subscription_plan_id: Some(half_day_plan), ..Default::default() }).unwrap();
        assert_eq!(by_plan.total_revenue, 5000.0);

        let by_half_day = get_financial_report_summary(&conn, &FinancialReportFilter { day_type: Some(DayType::HalfDay), ..Default::default() }).unwrap();
        assert_eq!(by_half_day.total_revenue, 5000.0);

        let by_full_day = get_financial_report_summary(&conn, &FinancialReportFilter { day_type: Some(DayType::FullDay), ..Default::default() }).unwrap();
        assert_eq!(by_full_day.total_revenue, 10000.0);

        let by_child = get_financial_report_summary(&conn, &FinancialReportFilter { child_id: Some(child_in_class), ..Default::default() }).unwrap();
        assert_eq!(by_child.total_revenue, 5000.0);
    }

    #[test]
    fn get_financial_report_summary_class_filter_never_matches_a_non_subscription_expense() {
        let conn = setup_db();
        let class_id = create_test_class(&conn);
        insert_raw_expense(&conn, 3000.0, "2026-01-10", None);

        let summary = get_financial_report_summary(&conn, &FinancialReportFilter { class_id: Some(class_id), ..Default::default() }).unwrap();

        assert_eq!(summary.total_expenses, 0.0, "a class filter can never match a transaction with no child/subscription link");
        assert_eq!(summary.total_transaction_count, 0);
    }

    #[test]
    fn multiple_payments_are_not_double_counted_in_the_summary() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        let summary = get_financial_report_summary(&conn, &FinancialReportFilter::default()).unwrap();

        assert_eq!(summary.total_revenue, 10000.0, "two separate payment transactions, summed once each, never double-counted");
        assert_eq!(summary.revenue_transaction_count, 2);
    }

    #[test]
    fn empty_result_produces_a_safe_zero_summary() {
        let conn = setup_db();

        let summary = get_financial_report_summary(&conn, &FinancialReportFilter { child_id: Some(999), ..Default::default() }).unwrap();

        assert_eq!(summary.total_revenue, 0.0);
        assert_eq!(summary.total_expenses, 0.0);
        assert_eq!(summary.net_balance, 0.0);
        assert_eq!(summary.average_revenue_transaction, 0.0, "must never divide by zero");
        assert_eq!(summary.average_expense_transaction, 0.0);
    }

    #[test]
    fn list_financial_report_pagination_is_correct() {
        let conn = setup_db();
        for day in 1..=5 {
            insert_raw_expense(&conn, 100.0, &format!("2026-01-{day:02}"), None);
        }

        let (rows, total) = list_financial_report(
            &conn,
            &FinancialReportListFilter { filter: FinancialReportFilter::default(), sort_column: "ft.entry_date", sort_direction: "ASC", page: 2, page_size: 2 },
        )
        .unwrap();

        assert_eq!(total, 5);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].entry_date, "2026-01-03");
    }

    #[test]
    fn list_financial_report_includes_a_non_subscription_expense_with_null_child_fields() {
        let conn = setup_db();
        insert_raw_expense(&conn, 500.0, "2026-01-05", None);

        let (rows, total) = list_financial_report(
            &conn,
            &FinancialReportListFilter { filter: FinancialReportFilter::default(), sort_column: "ft.entry_date", sort_direction: "ASC", page: 1, page_size: 25 },
        )
        .unwrap();

        assert_eq!(total, 1);
        assert_eq!(rows[0].child_id, None, "a non-subscription expense must never fabricate a child");
        assert_eq!(rows[0].class_name, None);
        assert_eq!(rows[0].amount, 500.0);
    }

    #[test]
    fn resolve_financial_report_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_financial_report_sort_column("entry_date"), Some("ft.entry_date"));
        assert_eq!(resolve_financial_report_sort_column("id; DROP TABLE financial_transactions"), None);
    }

    #[test]
    fn inclusive_day_span_counts_both_boundaries() {
        let conn = setup_db();
        assert_eq!(inclusive_day_span(&conn, "2026-01-01", "2026-01-01").unwrap(), 1);
        assert_eq!(inclusive_day_span(&conn, "2026-01-01", "2026-01-31").unwrap(), 31);
    }

    #[test]
    fn get_financial_trend_daily_fills_every_day_including_zero_days() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));
        insert_raw_expense(&conn, 1000.0, "2026-01-05", None);

        let points = get_financial_trend(&conn, &FinancialReportFilter::default(), "2026-01-01", "2026-01-10", TrendGranularity::Daily).unwrap();

        assert_eq!(points.len(), 10, "every day in range must produce one point, zero-filled or not");
        let day5 = points.iter().find(|p| p.period_label == "2026-01-05").unwrap();
        assert_eq!(day5.revenue, 10000.0);
        assert_eq!(day5.expenses, 1000.0);
        let day1 = points.iter().find(|p| p.period_label == "2026-01-01").unwrap();
        assert_eq!(day1.revenue, 0.0, "a day with no transaction must still appear, zero-valued");
        assert_eq!(day1.expenses, 0.0);
    }

    #[test]
    fn get_financial_trend_weekly_buckets_by_monday_start() {
        let conn = setup_db();
        // 2026-01-05 is a Monday; 2026-01-08 is in the same Monday-starting week.
        insert_raw_expense(&conn, 500.0, "2026-01-08", None);

        let points = get_financial_trend(&conn, &FinancialReportFilter::default(), "2026-01-01", "2026-01-31", TrendGranularity::Weekly).unwrap();

        let week = points.iter().find(|p| p.period_label == "2026-01-05").expect("the week starting Monday 2026-01-05 must exist");
        assert_eq!(week.expenses, 500.0);
    }

    #[test]
    fn get_financial_trend_monthly_buckets_by_calendar_month() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-03-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-15", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-03-10", Some(PaymentMethod::Card));

        let points = get_financial_trend(&conn, &FinancialReportFilter::default(), "2026-01-01", "2026-03-31", TrendGranularity::Monthly).unwrap();

        assert_eq!(points.len(), 3);
        assert_eq!(points[0].period_label, "2026-01");
        assert_eq!(points[0].revenue, 4000.0);
        assert_eq!(points[1].period_label, "2026-02");
        assert_eq!(points[1].revenue, 0.0, "a month with no transaction must still appear, zero-valued");
        assert_eq!(points[2].period_label, "2026-03");
        assert_eq!(points[2].revenue, 6000.0);
    }

    #[test]
    fn get_financial_trend_empty_range_returns_zero_safe_points() {
        let conn = setup_db();

        let points = get_financial_trend(&conn, &FinancialReportFilter::default(), "2026-01-01", "2026-01-05", TrendGranularity::Daily).unwrap();

        assert_eq!(points.len(), 5);
        assert!(points.iter().all(|p| p.revenue == 0.0 && p.expenses == 0.0));
    }

    #[test]
    fn get_revenue_by_payment_method_groups_correctly() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05", Some(PaymentMethod::Cash));
        register_payment(&mut conn, sub_id, 6000.0, "2026-01-20", Some(PaymentMethod::Card));

        let buckets = get_revenue_by_payment_method(&conn, &FinancialReportFilter::default()).unwrap();

        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].payment_method, Some(PaymentMethod::Card));
        assert_eq!(buckets[0].revenue, 6000.0);
        assert_eq!(buckets[1].payment_method, Some(PaymentMethod::Cash));
        assert_eq!(buckets[1].revenue, 4000.0);
    }

    #[test]
    fn get_revenue_by_payment_method_excludes_expenses() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe", None);
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));
        insert_raw_expense(&conn, 500.0, "2026-01-05", None);

        let buckets = get_revenue_by_payment_method(&conn, &FinancialReportFilter::default()).unwrap();

        let total: f64 = buckets.iter().map(|bucket| bucket.revenue).sum();
        assert_eq!(total, 10000.0, "an expense transaction must never appear in a revenue composition breakdown");
    }

    #[test]
    fn get_revenue_by_class_groups_unassigned_revenue_into_one_bucket() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let plan_id = create_test_plan(&conn, DayType::FullDay, 10000.0);

        let child_in_class = create_test_child(&mut conn, "Doe", Some(class_id));
        let sub_in_class = create_subscription(&conn, child_in_class, plan_id, "2026-01-01", "2026-01-31", Some(10000.0));
        register_payment(&mut conn, sub_in_class, 10000.0, "2026-01-05", Some(PaymentMethod::Cash));

        let child_no_class = create_test_child(&mut conn, "Kadi", None);
        let sub_no_class = create_subscription(&conn, child_no_class, plan_id, "2026-01-01", "2026-01-31", Some(5000.0));
        register_payment(&mut conn, sub_no_class, 5000.0, "2026-01-06", Some(PaymentMethod::Cash));

        let buckets = get_revenue_by_class(&conn, &FinancialReportFilter::default()).unwrap();

        assert_eq!(buckets.len(), 2);
        let class_bucket = buckets.iter().find(|bucket| bucket.class_id == Some(class_id)).unwrap();
        assert_eq!(class_bucket.revenue, 10000.0);
        let unassigned_bucket = buckets.iter().find(|bucket| bucket.class_id.is_none()).unwrap();
        assert_eq!(unassigned_bucket.revenue, 5000.0);
    }
}
