//! Repository layer for the Attendance Reports & Analytics Foundation
//! (Phase 12.1) — read-only aggregation over the existing
//! `attendance_records` table (Phase 11/11.1). Deliberately a
//! separate file from `attendance_repository.rs` rather than an
//! extension of it: that file (and `attendance_service.rs`) already
//! own the full check-in/check-out mutation surface and are large
//! enough (640+/1040+ lines) that bolting a second, unrelated
//! responsibility (read-only analytics) onto them would hurt
//! maintainability for no benefit — reporting never calls, and is
//! never called by, the mutation functions there. No new table, no
//! new migration: every value here is aggregated live from
//! `attendance_records` (joined with `children`/`classes` for display,
//! and `child_subscriptions`/`subscription_plans` for historical
//! `day_type` resolution), the same "read-projection struct, no new
//! table" precedent `attendance_repository.rs` itself already follows
//! for `ChildAttendanceRow`.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::attendance::AttendanceStatus;
use crate::models::attendance_report::{
    AttendanceReportRow, AttendanceSummary, ClassAttendanceBreakdownRow, DayTypeAttendanceBreakdownRow,
};
use crate::models::subscription_plan::DayType;

/// Columns allowed in `ORDER BY` for `list_attendance_report` — same
/// whitelist pattern, and the same three fields, as
/// `attendance_repository::ALLOWED_SORT_COLUMNS` (rule 40): a raw
/// frontend string is never interpolated into `ORDER BY`.
const ALLOWED_SORT_COLUMNS: &[(&str, &str)] = &[
    ("date", "ar.date"),
    ("created_at", "ar.created_at"),
    ("status", "ar.status"),
];

pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS
        .iter()
        .find(|(field, _)| *field == name)
        .map(|(_, column)| *column)
}

const REPORT_BASE_QUERY: &str = "
    FROM attendance_records ar
    JOIN children c ON c.id = ar.child_id
    LEFT JOIN classes cls ON cls.id = ar.class_id
";

/// Resolves the `day_type` of whichever `ACTIVE` child subscription
/// actually covered `ar.date` — a correlated subquery, evaluated once
/// per row by SQLite itself inside a single query (one IPC call, one
/// `Connection::prepare`), never one Rust-level round trip per row.
/// This is the same correlated-subquery-for-"this row's own current
/// thing" technique `child_subscription_repository::OVERVIEW_BASE_QUERY`
/// already uses (there: each child's own current subscription; here:
/// each attendance row's own date-correct subscription) — not a new
/// pattern invented for this phase. Indexed via the existing
/// `idx_child_subscriptions_child_id` (migration 0009); no new index
/// was needed (see this phase's own `DEVELOPMENT_LOG.md` entry for the
/// index-sufficiency analysis). Deliberately **not**
/// `child_subscription_repository::find_active_subscription_for_date`
/// (which resolves one child at a time, by design) — calling that
/// function once per report row would be exactly the N+1 pattern this
/// phase's own spec forbids.
const DAY_TYPE_SUBQUERY: &str = "
    (SELECT sp.day_type
     FROM child_subscriptions cs
     JOIN subscription_plans sp ON sp.id = cs.subscription_id
     WHERE cs.child_id = ar.child_id
       AND cs.status = 'ACTIVE'
       AND cs.start_date <= ar.date
       AND cs.end_date >= ar.date
     ORDER BY cs.start_date DESC LIMIT 1)
";

const REPORT_ROW_SELECT_COLUMNS: &str = "ar.id, ar.child_id, c.first_name, c.last_name, c.registration_number, c.photo_path, \
     ar.class_id, cls.name, ar.date, ar.status, ar.method, ar.check_in_time, ar.check_out_time, ar.notes";

fn map_row_to_attendance_report_row(row: &Row) -> rusqlite::Result<AttendanceReportRow> {
    Ok(AttendanceReportRow {
        id: row.get(0)?,
        child_id: row.get(1)?,
        child_first_name: row.get(2)?,
        child_last_name: row.get(3)?,
        registration_number: row.get(4)?,
        child_photo_path: row.get(5)?,
        class_id: row.get(6)?,
        class_name: row.get(7)?,
        date: row.get(8)?,
        status: row.get(9)?,
        method: row.get(10)?,
        check_in_time: row.get(11)?,
        check_out_time: row.get(12)?,
        notes: row.get(13)?,
        day_type: row.get(14)?,
    })
}

/// Already-validated filters shared by every report in this module —
/// the same AND-combined-filters shape as `AttendanceListFilter`/
/// `FinancialTransactionListFilter`, extended with `child_id` (needed
/// by the Child Attendance Report, absent from the mutation-side
/// `AttendanceListFilter` because nothing there ever needed to filter
/// "all of one child's records" — `list_attendance_history_for_child`
/// already covers that unfiltered case) and `day_type` (resolved via
/// `DAY_TYPE_SUBQUERY`, per this phase's own "day_type as an optional
/// filter dimension" instruction).
#[derive(Debug, Default)]
pub(crate) struct AttendanceReportFilter {
    pub class_id: Option<i64>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<AttendanceStatus>,
    pub day_type: Option<DayType>,
}

/// Builds the `WHERE` clause (if any) and its bound parameters for
/// `filter`, shared by every aggregation/listing function below — the
/// one place this AND-combined condition set is assembled, so a
/// summary and its matching detail list can never silently drift
/// apart.
fn build_conditions(filter: &AttendanceReportFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(class_id) = filter.class_id {
        conditions.push("ar.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(child_id) = filter.child_id {
        conditions.push("ar.child_id = ?".to_string());
        params.push(Box::new(child_id));
    }

    if let Some(date_from) = &filter.date_from {
        conditions.push("ar.date >= ?".to_string());
        params.push(Box::new(date_from.clone()));
    }

    if let Some(date_to) = &filter.date_to {
        conditions.push("ar.date <= ?".to_string());
        params.push(Box::new(date_to.clone()));
    }

    if let Some(status) = filter.status {
        conditions.push("ar.status = ?".to_string());
        params.push(Box::new(status));
    }

    if let Some(day_type) = filter.day_type {
        conditions.push(format!("{DAY_TYPE_SUBQUERY} = ?"));
        params.push(Box::new(day_type));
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

/// Computes the one canonical attendance rate: `(present + late) /
/// total`, as a percentage, `0.0` when `total == 0` — see
/// `AttendanceSummary`'s own doc comment for the full reasoning.
/// `pub(crate)` so the service layer's own summary-wrapping functions
/// (class/child/period) can reuse this exact formula instead of
/// recomputing it.
pub(crate) fn compute_attendance_rate(present: i64, late: i64, total: i64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    ((present + late) as f64 / total as f64) * 100.0
}

/// One aggregate `AttendanceSummary` for every attendance record
/// matching `filter` — a single `COUNT`/`CASE` query, never a loop
/// counting rows fetched into Rust.
pub(crate) fn get_attendance_summary(conn: &Connection, filter: &AttendanceReportFilter) -> rusqlite::Result<AttendanceSummary> {
    let (conditions, params) = build_conditions(filter);
    let where_sql = where_clause(&conditions);

    let sql = format!(
        "SELECT
            COUNT(*),
            COALESCE(SUM(CASE WHEN ar.status = 'PRESENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'ABSENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'LATE' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'EXCUSED' THEN 1 ELSE 0 END), 0)
         {REPORT_BASE_QUERY} {where_sql}"
    );

    let (total, present, absent, late, excused): (i64, i64, i64, i64, i64) = conn.query_row(
        &sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    )?;

    Ok(AttendanceSummary {
        total,
        present,
        absent,
        late,
        excused,
        attendance_rate: compute_attendance_rate(present, late, total),
    })
}

/// Already-validated listing parameters for `list_attendance_report` —
/// `AttendanceReportFilter` plus pagination/sort, same shape as every
/// other `*ListFilter` in this project.
pub(crate) struct AttendanceReportListFilter {
    pub filter: AttendanceReportFilter,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// Returns one page of *existing* attendance records matching
/// `filter`, enriched with the historically-correct `day_type`, plus
/// the total number of matching rows (before pagination) — same
/// two-query shape as `attendance_repository::list_attendance`. Backs
/// every report's own detail table (Daily/Class/Child).
pub(crate) fn list_attendance_report(
    conn: &Connection,
    filter: &AttendanceReportListFilter,
) -> rusqlite::Result<(Vec<AttendanceReportRow>, i64)> {
    let (conditions, mut params) = build_conditions(&filter.filter);
    let where_sql = where_clause(&conditions);

    let count_sql = format!("SELECT COUNT(*) {REPORT_BASE_QUERY} {where_sql}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {REPORT_ROW_SELECT_COLUMNS}, {DAY_TYPE_SUBQUERY} \
         {REPORT_BASE_QUERY} {where_sql} ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_attendance_report_row,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

/// The Period/Monthly Overview's optional "by class" breakdown — one
/// `GROUP BY ar.class_id` query, bounded by the number of distinct
/// classes that have any attendance in range (never by row count).
/// Classes with zero matching rows are simply absent, same "only real
/// rows" rule every report in this module follows. A row with
/// `class_id IS NULL` (attendance recorded with no class — manual
/// entry without a class selected) is excluded from this breakdown;
/// it is still counted in the overall `AttendanceSummary`.
pub(crate) fn get_class_breakdown(
    conn: &Connection,
    date_from: &str,
    date_to: &str,
) -> rusqlite::Result<Vec<ClassAttendanceBreakdownRow>> {
    let sql = format!(
        "SELECT
            ar.class_id,
            cls.name,
            COUNT(*),
            COALESCE(SUM(CASE WHEN ar.status = 'PRESENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'ABSENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'LATE' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'EXCUSED' THEN 1 ELSE 0 END), 0)
         {REPORT_BASE_QUERY}
         WHERE ar.date >= ?1 AND ar.date <= ?2 AND ar.class_id IS NOT NULL
         GROUP BY ar.class_id, cls.name
         ORDER BY cls.name ASC"
    );

    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map((date_from, date_to), |row| {
            let (total, present, absent, late, excused): (i64, i64, i64, i64, i64) =
                (row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?);
            Ok(ClassAttendanceBreakdownRow {
                class_id: row.get(0)?,
                class_name: row.get(1)?,
                summary: AttendanceSummary {
                    total,
                    present,
                    absent,
                    late,
                    excused,
                    attendance_rate: compute_attendance_rate(present, late, total),
                },
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(rows)
}

/// The Period/Monthly Overview's optional "by HALF_DAY/FULL_DAY"
/// breakdown — one `GROUP BY` on `DAY_TYPE_SUBQUERY`, bounded by at
/// most 3 groups (`HALF_DAY`, `FULL_DAY`, and `NULL` for rows whose
/// historical subscription could not be resolved).
pub(crate) fn get_day_type_breakdown(
    conn: &Connection,
    date_from: &str,
    date_to: &str,
) -> rusqlite::Result<Vec<DayTypeAttendanceBreakdownRow>> {
    let sql = format!(
        "SELECT
            {DAY_TYPE_SUBQUERY} AS resolved_day_type,
            COUNT(*),
            COALESCE(SUM(CASE WHEN ar.status = 'PRESENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'ABSENT' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'LATE' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN ar.status = 'EXCUSED' THEN 1 ELSE 0 END), 0)
         {REPORT_BASE_QUERY}
         WHERE ar.date >= ?1 AND ar.date <= ?2
         GROUP BY resolved_day_type"
    );

    let mut statement = conn.prepare(&sql)?;
    let rows = statement
        .query_map((date_from, date_to), |row| {
            let (total, present, absent, late, excused): (i64, i64, i64, i64, i64) =
                (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?);
            Ok(DayTypeAttendanceBreakdownRow {
                day_type: row.get(0)?,
                summary: AttendanceSummary {
                    total,
                    present,
                    absent,
                    late,
                    excused,
                    attendance_rate: compute_attendance_rate(present, late, total),
                },
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(rows)
}

/// Average check-in/check-out time for one child's attendance in
/// `[date_from, date_to]`, as local-time `"HH:MM"` strings — `None`
/// for either when there is nothing non-null to average. Implemented
/// for the Child Attendance Report only (per this phase's own "if
/// average time adds disproportionate complexity, implement it only
/// for Child report" guidance) — a class-wide or period-wide average
/// check-in time is a materially fuzzier number (averaging across many
/// different children's own different schedules) with no requested
/// use, so it was not built. Converts each RFC3339 UTC timestamp to
/// local seconds-since-midnight (`strftime(..., 'localtime')`, the
/// same local-time convention `attendance_service::current_local_minutes_since_midnight`
/// already established for checkout thresholds), averages the
/// non-null values in SQL (`AVG` ignores `NULL` automatically — never
/// an average of formatted strings), then formats the single
/// resulting average back to `"HH:MM"` here in Rust.
pub(crate) fn get_average_check_times(
    conn: &Connection,
    child_id: i64,
    date_from: &str,
    date_to: &str,
) -> rusqlite::Result<(Option<String>, Option<String>)> {
    let sql = "SELECT
            AVG(CASE WHEN check_in_time IS NOT NULL THEN
                CAST(strftime('%H', check_in_time, 'localtime') AS INTEGER) * 3600
                + CAST(strftime('%M', check_in_time, 'localtime') AS INTEGER) * 60
                + CAST(strftime('%S', check_in_time, 'localtime') AS INTEGER)
            END),
            AVG(CASE WHEN check_out_time IS NOT NULL THEN
                CAST(strftime('%H', check_out_time, 'localtime') AS INTEGER) * 3600
                + CAST(strftime('%M', check_out_time, 'localtime') AS INTEGER) * 60
                + CAST(strftime('%S', check_out_time, 'localtime') AS INTEGER)
            END)
         FROM attendance_records
         WHERE child_id = ?1 AND date >= ?2 AND date <= ?3";

    let (avg_check_in_seconds, avg_check_out_seconds): (Option<f64>, Option<f64>) =
        conn.query_row(sql, (child_id, date_from, date_to), |row| Ok((row.get(0)?, row.get(1)?)))?;

    Ok((
        avg_check_in_seconds.map(format_seconds_as_hh_mm),
        avg_check_out_seconds.map(format_seconds_as_hh_mm),
    ))
}

/// Formats a seconds-since-midnight value (possibly fractional, since
/// it is an `AVG`) as local `"HH:MM"`.
fn format_seconds_as_hh_mm(total_seconds: f64) -> String {
    let total_seconds = total_seconds.round() as i64;
    let hours = (total_seconds / 3600) % 24;
    let minutes = (total_seconds % 3600) / 60;
    format!("{hours:02}:{minutes:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::attendance::AttendanceMethod;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::models::subscription_plan::{SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::attendance_repository::{self, NewAttendanceRecord};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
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

    fn create_test_plan_with_day_type(conn: &Connection, day_type: DayType) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Test".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 8000.0,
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

    fn create_active_subscription(conn: &Connection, child_id: i64, plan_id: i64, start_date: &str, end_date: &str) {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: start_date.to_string(),
                end_date: end_date.to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
    }

    fn create_record(
        conn: &Connection,
        child_id: i64,
        class_id: Option<i64>,
        date: &str,
        status: AttendanceStatus,
        check_in_time: Option<&str>,
    ) -> i64 {
        attendance_repository::create_attendance_record(
            conn,
            &NewAttendanceRecord {
                child_id,
                class_id,
                date: date.to_string(),
                status,
                method: AttendanceMethod::Manual,
                check_in_time: check_in_time.map(str::to_string),
                notes: None,
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn get_attendance_summary_counts_every_status_correctly() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn, "Doe", None);
        let child_b = create_test_child(&mut conn, "Kadi", None);
        let child_c = create_test_child(&mut conn, "Ben", None);
        let child_d = create_test_child(&mut conn, "Zed", None);
        create_record(&conn, child_a, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        create_record(&conn, child_b, None, "2026-01-05", AttendanceStatus::Absent, None);
        create_record(&conn, child_c, None, "2026-01-05", AttendanceStatus::Late, Some("2026-01-05T09:00:00.000Z"));
        create_record(&conn, child_d, None, "2026-01-05", AttendanceStatus::Excused, None);

        let summary = get_attendance_summary(
            &conn,
            &AttendanceReportFilter { date_from: Some("2026-01-05".to_string()), date_to: Some("2026-01-05".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.total, 4);
        assert_eq!(summary.present, 1);
        assert_eq!(summary.absent, 1);
        assert_eq!(summary.late, 1);
        assert_eq!(summary.excused, 1);
    }

    #[test]
    fn attendance_rate_counts_present_and_late_but_not_excused_or_absent() {
        // 1 present + 1 late out of 4 total = 50%.
        assert_eq!(compute_attendance_rate(1, 1, 4), 50.0);
        // Nobody present/late, 2 absent/excused out of 2 = 0%.
        assert_eq!(compute_attendance_rate(0, 0, 2), 0.0);
        // No records at all: never a division-by-zero panic.
        assert_eq!(compute_attendance_rate(0, 0, 0), 0.0);
    }

    #[test]
    fn date_filter_isolates_the_correct_records() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        let other_child = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, other_child, None, "2026-01-06", AttendanceStatus::Present, Some("2026-01-06T08:00:00.000Z"));

        let summary = get_attendance_summary(
            &conn,
            &AttendanceReportFilter { date_from: Some("2026-01-05".to_string()), date_to: Some("2026-01-05".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.total, 1);
    }

    #[test]
    fn date_range_is_inclusive_on_both_ends() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-01", AttendanceStatus::Present, Some("2026-01-01T08:00:00.000Z"));
        let child_2 = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, child_2, None, "2026-01-10", AttendanceStatus::Present, Some("2026-01-10T08:00:00.000Z"));
        let child_3 = create_test_child(&mut conn, "Ben", None);
        create_record(&conn, child_3, None, "2026-01-15", AttendanceStatus::Present, Some("2026-01-15T08:00:00.000Z"));

        let summary = get_attendance_summary(
            &conn,
            &AttendanceReportFilter { date_from: Some("2026-01-01".to_string()), date_to: Some("2026-01-10".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.total, 2, "both boundary dates must be included");
    }

    #[test]
    fn class_filter_isolates_the_correct_historical_class() {
        let mut conn = setup_db();
        let old_class = create_test_class(&conn);
        let new_class = create_test_class(&conn);
        let child_id = create_test_child(&mut conn, "Doe", Some(new_class));
        // Attendance recorded while the child was still in the old class.
        create_record(&conn, child_id, Some(old_class), "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        // Child moved; attendance recorded under the new class.
        create_record(&conn, child_id, Some(new_class), "2026-02-05", AttendanceStatus::Present, Some("2026-02-05T08:00:00.000Z"));

        let old_class_summary = get_attendance_summary(&conn, &AttendanceReportFilter { class_id: Some(old_class), ..Default::default() }).unwrap();
        let new_class_summary = get_attendance_summary(&conn, &AttendanceReportFilter { class_id: Some(new_class), ..Default::default() }).unwrap();

        assert_eq!(old_class_summary.total, 1, "the old class must still show the historically-recorded attendance");
        assert_eq!(new_class_summary.total, 1);
    }

    #[test]
    fn child_filter_returns_only_the_selected_child() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn, "Doe", None);
        let child_b = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, child_a, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        create_record(&conn, child_b, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));

        let summary = get_attendance_summary(&conn, &AttendanceReportFilter { child_id: Some(child_a), ..Default::default() }).unwrap();

        assert_eq!(summary.total, 1);
    }

    #[test]
    fn empty_date_range_returns_a_valid_zero_summary() {
        let conn = setup_db();

        let summary = get_attendance_summary(
            &conn,
            &AttendanceReportFilter { date_from: Some("2099-01-01".to_string()), date_to: Some("2099-01-31".to_string()), ..Default::default() },
        )
        .unwrap();

        assert_eq!(summary.total, 0);
        assert_eq!(summary.attendance_rate, 0.0);
    }

    #[test]
    fn list_attendance_report_resolves_historically_correct_day_type() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        let half_day_plan = create_test_plan_with_day_type(&conn, DayType::HalfDay);
        let full_day_plan = create_test_plan_with_day_type(&conn, DayType::FullDay);
        create_active_subscription(&conn, child_id, half_day_plan, "2026-01-01", "2026-01-31");
        create_active_subscription(&conn, child_id, full_day_plan, "2026-02-01", "2026-02-28");
        create_record(&conn, child_id, None, "2026-01-15", AttendanceStatus::Present, Some("2026-01-15T08:00:00.000Z"));
        create_record(&conn, child_id, None, "2026-02-15", AttendanceStatus::Present, Some("2026-02-15T08:00:00.000Z"));

        let (rows, total) = list_attendance_report(
            &conn,
            &AttendanceReportListFilter {
                filter: AttendanceReportFilter { child_id: Some(child_id), ..Default::default() },
                sort_column: "ar.date",
                sort_direction: "ASC",
                page: 1,
                page_size: 25,
            },
        )
        .unwrap();

        assert_eq!(total, 2);
        assert_eq!(rows[0].date, "2026-01-15");
        assert_eq!(rows[0].day_type, Some(DayType::HalfDay));
        assert_eq!(rows[1].date, "2026-02-15");
        assert_eq!(rows[1].day_type, Some(DayType::FullDay));
    }

    #[test]
    fn list_attendance_report_day_type_is_none_without_an_active_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-15", AttendanceStatus::Present, Some("2026-01-15T08:00:00.000Z"));

        let (rows, _) = list_attendance_report(
            &conn,
            &AttendanceReportListFilter {
                filter: AttendanceReportFilter::default(),
                sort_column: "ar.date",
                sort_direction: "ASC",
                page: 1,
                page_size: 25,
            },
        )
        .unwrap();

        assert_eq!(rows[0].day_type, None);
    }

    #[test]
    fn list_attendance_report_pagination_is_correct() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        for day in 1..=5 {
            create_record(&conn, child_id, None, &format!("2026-01-{day:02}"), AttendanceStatus::Present, Some("2026-01-01T08:00:00.000Z"));
        }

        let (rows, total) = list_attendance_report(
            &conn,
            &AttendanceReportListFilter {
                filter: AttendanceReportFilter::default(),
                sort_column: "ar.date",
                sort_direction: "ASC",
                page: 2,
                page_size: 2,
            },
        )
        .unwrap();

        assert_eq!(total, 5);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].date, "2026-01-03", "page 2 of 2-per-page should start at the 3rd day");
    }

    #[test]
    fn null_check_out_time_is_handled_safely_in_averages() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        // ABSENT record: both check_in_time and check_out_time are NULL.
        let other_day_child = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, other_day_child, None, "2026-01-06", AttendanceStatus::Absent, None);

        let (avg_check_in, avg_check_out) = get_average_check_times(&conn, child_id, "2026-01-01", "2026-01-31").unwrap();

        assert!(avg_check_in.is_some());
        assert_eq!(avg_check_out, None, "no checkout was ever recorded, so the average must be None, never a fabricated value");
    }

    #[test]
    fn average_check_in_time_formats_as_hh_mm() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        create_record(&conn, child_id, None, "2026-01-06", AttendanceStatus::Present, Some("2026-01-06T08:30:00.000Z"));

        let (avg_check_in, _) = get_average_check_times(&conn, child_id, "2026-01-01", "2026-01-31").unwrap();

        // Both timestamps are UTC "Z" — on a host with a UTC (or
        // UTC-matching) local timezone this averages to 08:15; the
        // important, environment-independent assertion is that a
        // value was computed and is in HH:MM shape, not its exact
        // digits (which shift with the test host's own local timezone
        // offset, same as every other "localtime"-based computation
        // already accepted in this project, e.g. checkout thresholds).
        let value = avg_check_in.expect("average should be computed from two present check-ins");
        assert_eq!(value.len(), 5);
        assert_eq!(value.chars().nth(2), Some(':'));
    }

    #[test]
    fn get_class_breakdown_groups_by_historical_class_and_excludes_null_class() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child_in_class = create_test_child(&mut conn, "Doe", Some(class_id));
        let child_no_class = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, child_in_class, Some(class_id), "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));
        create_record(&conn, child_no_class, None, "2026-01-05", AttendanceStatus::Present, Some("2026-01-05T08:00:00.000Z"));

        let breakdown = get_class_breakdown(&conn, "2026-01-01", "2026-01-31").unwrap();

        assert_eq!(breakdown.len(), 1, "the NULL-class row must not produce its own breakdown entry");
        assert_eq!(breakdown[0].class_id, class_id);
        assert_eq!(breakdown[0].summary.total, 1);
    }

    #[test]
    fn get_day_type_breakdown_is_historically_correct() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        let half_day_plan = create_test_plan_with_day_type(&conn, DayType::HalfDay);
        create_active_subscription(&conn, child_id, half_day_plan, "2026-01-01", "2026-01-31");
        create_record(&conn, child_id, None, "2026-01-15", AttendanceStatus::Present, Some("2026-01-15T08:00:00.000Z"));
        let other_child = create_test_child(&mut conn, "Kadi", None);
        create_record(&conn, other_child, None, "2026-01-16", AttendanceStatus::Present, Some("2026-01-16T08:00:00.000Z"));

        let breakdown = get_day_type_breakdown(&conn, "2026-01-01", "2026-01-31").unwrap();

        let half_day_entry = breakdown.iter().find(|row| row.day_type == Some(DayType::HalfDay)).expect("half-day bucket");
        assert_eq!(half_day_entry.summary.total, 1);
        let unresolved_entry = breakdown.iter().find(|row| row.day_type.is_none()).expect("unresolved bucket");
        assert_eq!(unresolved_entry.summary.total, 1);
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("date"), Some("ar.date"));
        assert_eq!(resolve_sort_column("id; DROP TABLE attendance_records"), None);
    }
}
