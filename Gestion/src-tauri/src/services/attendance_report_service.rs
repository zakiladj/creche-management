//! Service layer for the Attendance Reports & Analytics Foundation
//! (Phase 12.1) — a deliberately separate file from
//! `attendance_service.rs` (see `attendance_report_repository.rs`'s
//! own top-of-file note for why). Every function here is read-only:
//! none of them call any mutation function in `attendance_repository.rs`,
//! and none of the four report views can create, update, or delete an
//! attendance record.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::attendance::AttendanceStatus;
use crate::models::attendance_report::{
    AttendanceReportRow, AttendanceSummary, ChildAttendanceSummary, ClassAttendanceSummary, PeriodAttendanceOverview,
};
use crate::models::subscription_plan::DayType;
use crate::models::PagedResult;
use crate::repositories::attendance_report_repository::{
    self, AttendanceReportFilter, AttendanceReportListFilter,
};
use crate::repositories::child_repository;
use crate::repositories::class_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "ar.date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

/// Duplicated from `attendance_service`/`child_service` (private in
/// both, and both files are off-limits to modify this phase) — format
/// validation only (`YYYY-MM-DD`, real calendar date). Same documented
/// tradeoff made repeatedly in this project.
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

fn parse_status(value: &str) -> Result<AttendanceStatus, AppError> {
    AttendanceStatus::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_day_type(value: &str) -> Result<DayType, AppError> {
    DayType::parse(value.trim()).map_err(AppError::Validation)
}

/// Validates and normalizes an optional `(date_from, date_to)` pair:
/// each, if present, must be a real calendar date, and when both are
/// present `date_from` must not be after `date_to` —
/// `AppError::Validation`, per this phase's own explicit example,
/// otherwise. A range with only one bound, or neither, is valid (an
/// open-ended filter), mirroring `attendance_service::list_attendance`'s
/// own `date_from`/`date_to` handling.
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

/// Raw input shared by `get_attendance_summary`/`list_attendance_report`
/// — every field optional, an absent filter simply means "no
/// restriction on this dimension", the same convention
/// `ListAttendanceInput`/`ListFinancialTransactionsInput` already use.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct AttendanceReportFilterInput {
    pub class_id: Option<i64>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub day_type: Option<String>,
}

fn build_filter(input: &AttendanceReportFilterInput) -> Result<AttendanceReportFilter, AppError> {
    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let status = match normalize_optional(&input.status) {
        Some(raw) => Some(parse_status(&raw)?),
        None => None,
    };

    let day_type = match normalize_optional(&input.day_type) {
        Some(raw) => Some(parse_day_type(&raw)?),
        None => None,
    };

    Ok(AttendanceReportFilter {
        class_id: input.class_id,
        child_id: input.child_id,
        date_from,
        date_to,
        status,
        day_type,
    })
}

/// Returns one `AttendanceSummary` for every attendance record
/// matching `input` — backs the Daily/Class/Period reports' own
/// top-level stat cards (each simply supplies a different combination
/// of `class_id`/`date_from`/`date_to`).
pub(crate) fn get_attendance_summary(conn: &Connection, input: AttendanceReportFilterInput) -> Result<AttendanceSummary, AppError> {
    let filter = build_filter(&input)?;
    Ok(attendance_report_repository::get_attendance_summary(conn, &filter)?)
}

/// Raw input for `list_attendance_report` — `AttendanceReportFilterInput`
/// plus pagination/sort, same convention as `ListAttendanceInput`.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct AttendanceReportListInput {
    pub class_id: Option<i64>,
    pub child_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub day_type: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of attendance report rows — backs every report's own
/// detail table (Daily/Class/Child).
pub(crate) fn list_attendance_report(
    conn: &Connection,
    input: AttendanceReportListInput,
) -> Result<PagedResult<AttendanceReportRow>, AppError> {
    let filter = build_filter(&AttendanceReportFilterInput {
        class_id: input.class_id,
        child_id: input.child_id,
        date_from: input.date_from,
        date_to: input.date_to,
        status: input.status,
        day_type: input.day_type,
    })?;

    let page = input.page.unwrap_or(DEFAULT_PAGE);
    if page < 1 {
        return Err(AppError::Validation("page must be at least 1".to_string()));
    }

    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
    if page_size < 1 {
        return Err(AppError::Validation("page_size must be at least 1".to_string()));
    }
    if page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation(format!("page_size must not exceed {MAX_PAGE_SIZE}")));
    }

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(raw) => attendance_report_repository::resolve_sort_column(&raw)
            .ok_or_else(|| AppError::Validation(format!("unknown sort field '{raw}'")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match normalize_optional(&input.sort_direction).as_deref() {
        Some("ASC") | Some("asc") => "ASC",
        _ => DEFAULT_SORT_DIRECTION,
    };

    let (items, total_items) = attendance_report_repository::list_attendance_report(
        conn,
        &AttendanceReportListFilter { filter, sort_column, sort_direction, page, page_size },
    )?;

    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Raw input for `get_class_attendance_summary`.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ClassAttendanceSummaryInput {
    pub class_id: i64,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// One class's attendance summary for a date/date range —
/// `AppError::NotFound` for an unknown `class_id`. `total_children_in_class`
/// reuses the existing `child_repository::count_children_in_class`
/// unchanged (that class's *current* roster size — see
/// `ClassAttendanceSummary`'s own doc comment on why this is shown for
/// context only, never as the attendance-rate denominator).
pub(crate) fn get_class_attendance_summary(
    conn: &Connection,
    input: ClassAttendanceSummaryInput,
) -> Result<ClassAttendanceSummary, AppError> {
    let class = class_repository::get_class_by_id(conn, input.class_id)?
        .ok_or_else(|| AppError::NotFound(format!("class {} not found", input.class_id)))?;

    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let summary = attendance_report_repository::get_attendance_summary(
        conn,
        &AttendanceReportFilter { class_id: Some(input.class_id), date_from, date_to, ..Default::default() },
    )?;

    let total_children_in_class = child_repository::count_children_in_class(conn, input.class_id)?;

    Ok(ClassAttendanceSummary { class_id: class.id, class_name: class.name, total_children_in_class, summary })
}

/// Raw input for `get_child_attendance_summary`.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ChildAttendanceSummaryInput {
    pub child_id: i64,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// One child's attendance summary for a date range —
/// `AppError::NotFound` for an unknown `child_id`. `current_class_id`/
/// `current_class_name` reflect the child's *current* class
/// (`children.class_id`), deliberately distinct from the historically
/// -stored `class_id` on each row of that child's own
/// `list_attendance_report` result — see `ChildAttendanceSummary`'s
/// own doc comment. Average check-in/check-out times are computed
/// here only (see `attendance_report_repository::get_average_check_times`'s
/// own doc comment for why).
pub(crate) fn get_child_attendance_summary(
    conn: &Connection,
    input: ChildAttendanceSummaryInput,
) -> Result<ChildAttendanceSummary, AppError> {
    let child = child_repository::find_by_id(conn, input.child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {} not found", input.child_id)))?;

    let (date_from, date_to) = validate_date_range(&input.date_from, &input.date_to)?;

    let summary = attendance_report_repository::get_attendance_summary(
        conn,
        &AttendanceReportFilter { child_id: Some(input.child_id), date_from: date_from.clone(), date_to: date_to.clone(), ..Default::default() },
    )?;

    // The average-time query needs concrete bounds (it scans this
    // child's own rows directly, not through the generic filter
    // builder above) — default to the widest possible range when
    // either bound was left open, so "no date filter" still averages
    // over every recorded day, consistent with `get_attendance_summary`
    // leaving both bounds unset meaning "no restriction".
    let average_date_from = date_from.clone().unwrap_or_else(|| "0000-01-01".to_string());
    let average_date_to = date_to.clone().unwrap_or_else(|| "9999-12-31".to_string());
    let (average_check_in_time, average_check_out_time) =
        attendance_report_repository::get_average_check_times(conn, input.child_id, &average_date_from, &average_date_to)?;

    let current_class_name = match child.class_id {
        Some(class_id) => class_repository::get_class_by_id(conn, class_id)?.map(|class| class.name),
        None => None,
    };

    Ok(ChildAttendanceSummary {
        child_id: child.id,
        child_first_name: child.first_name,
        child_last_name: child.last_name,
        registration_number: child.registration_number,
        current_class_id: child.class_id,
        current_class_name,
        summary,
        average_check_in_time,
        average_check_out_time,
    })
}

/// Raw input for `get_period_attendance_overview`. Unlike the other
/// three reports, both dates are required: a Period/Monthly Overview
/// has no sensible meaning over an unbounded range, and the frontend
/// always resolves a concrete range from its own presets
/// ("Aujourd'hui"/"Cette semaine"/"Ce mois"/"Entre deux dates")
/// before calling this.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct PeriodAttendanceOverviewInput {
    pub date_from: String,
    pub date_to: String,
}

/// The broader Period/Monthly Overview: one summary for the whole
/// range plus the "by class" and "by HALF_DAY/FULL_DAY" breakdowns.
pub(crate) fn get_period_attendance_overview(
    conn: &Connection,
    input: PeriodAttendanceOverviewInput,
) -> Result<PeriodAttendanceOverview, AppError> {
    let date_from = parse_iso_date("date_from", &input.date_from)?;
    let date_to = parse_iso_date("date_to", &input.date_to)?;
    if date_from > date_to {
        return Err(AppError::Validation("date_from must not be after date_to".to_string()));
    }

    let summary = attendance_report_repository::get_attendance_summary(
        conn,
        &AttendanceReportFilter { date_from: Some(date_from.clone()), date_to: Some(date_to.clone()), ..Default::default() },
    )?;
    let by_class = attendance_report_repository::get_class_breakdown(conn, &date_from, &date_to)?;
    let by_day_type = attendance_report_repository::get_day_type_breakdown(conn, &date_from, &date_to)?;

    Ok(PeriodAttendanceOverview { summary, by_class, by_day_type })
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

    fn create_record(conn: &Connection, child_id: i64, class_id: Option<i64>, date: &str, status: AttendanceStatus) -> i64 {
        attendance_repository::create_attendance_record(
            conn,
            &NewAttendanceRecord {
                child_id,
                class_id,
                date: date.to_string(),
                status,
                method: AttendanceMethod::Manual,
                check_in_time: Some(format!("{date}T08:00:00.000Z")),
                notes: None,
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn get_attendance_summary_applies_filters() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe", None);
        create_record(&conn, child_id, None, "2026-01-05", AttendanceStatus::Present);

        let summary = get_attendance_summary(
            &conn,
            AttendanceReportFilterInput {
                date_from: Some("2026-01-05".to_string()),
                date_to: Some("2026-01-05".to_string()),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(summary.total, 1);
        assert_eq!(summary.attendance_rate, 100.0);
    }

    #[test]
    fn rejects_an_invalid_date_range() {
        let conn = setup_db();

        let result = get_attendance_summary(
            &conn,
            AttendanceReportFilterInput {
                date_from: Some("2026-02-01".to_string()),
                date_to: Some("2026-01-01".to_string()),
                ..Default::default()
            },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_malformed_date() {
        let conn = setup_db();

        let result = get_attendance_summary(
            &conn,
            AttendanceReportFilterInput { date_from: Some("05/01/2026".to_string()), ..Default::default() },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_attendance_report_rejects_an_unknown_sort_field() {
        let conn = setup_db();

        let result = list_attendance_report(
            &conn,
            AttendanceReportListInput { sort_by: Some("id; DROP TABLE attendance_records".to_string()), ..Default::default() },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_attendance_report_rejects_page_size_over_max() {
        let conn = setup_db();

        let result = list_attendance_report(&conn, AttendanceReportListInput { page_size: Some(101), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_class_attendance_summary_rejects_an_unknown_class() {
        let conn = setup_db();

        let result =
            get_class_attendance_summary(&conn, ClassAttendanceSummaryInput { class_id: 999, date_from: None, date_to: None });

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn get_class_attendance_summary_includes_current_roster_size() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child_id = create_test_child(&mut conn, "Doe", Some(class_id));
        create_record(&conn, child_id, Some(class_id), "2026-01-05", AttendanceStatus::Present);

        let result =
            get_class_attendance_summary(&conn, ClassAttendanceSummaryInput { class_id, date_from: None, date_to: None }).unwrap();

        assert_eq!(result.total_children_in_class, 1);
        assert_eq!(result.summary.total, 1);
    }

    #[test]
    fn get_child_attendance_summary_rejects_an_unknown_child() {
        let conn = setup_db();

        let result =
            get_child_attendance_summary(&conn, ChildAttendanceSummaryInput { child_id: 999, date_from: None, date_to: None });

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn get_child_attendance_summary_resolves_current_class_and_averages() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child_id = create_test_child(&mut conn, "Doe", Some(class_id));
        create_record(&conn, child_id, Some(class_id), "2026-01-05", AttendanceStatus::Present);
        create_record(&conn, child_id, Some(class_id), "2026-01-06", AttendanceStatus::Absent);

        let result =
            get_child_attendance_summary(&conn, ChildAttendanceSummaryInput { child_id, date_from: None, date_to: None }).unwrap();

        assert_eq!(result.current_class_id, Some(class_id));
        assert_eq!(result.current_class_name.as_deref(), Some("Petite Section"));
        assert_eq!(result.summary.total, 2);
        assert_eq!(result.summary.present, 1);
        assert_eq!(result.summary.absent, 1);
        assert!(result.average_check_in_time.is_some(), "one PRESENT record has a check-in to average");
    }

    #[test]
    fn get_period_attendance_overview_requires_both_dates_and_rejects_an_invalid_range() {
        let conn = setup_db();

        let result = get_period_attendance_overview(
            &conn,
            PeriodAttendanceOverviewInput { date_from: "2026-02-01".to_string(), date_to: "2026-01-01".to_string() },
        );

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_period_attendance_overview_includes_breakdowns() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let half_day_plan = subscription_plan_repository::create_subscription_plan(
            &conn,
            &NewSubscriptionPlan {
                title: "Abonnement Test".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 8000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::HalfDay,
            },
        )
        .unwrap()
        .id;
        let child_id = create_test_child(&mut conn, "Doe", Some(class_id));
        child_subscription_repository::create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: half_day_plan,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        create_record(&conn, child_id, Some(class_id), "2026-01-05", AttendanceStatus::Present);

        let overview = get_period_attendance_overview(
            &conn,
            PeriodAttendanceOverviewInput { date_from: "2026-01-01".to_string(), date_to: "2026-01-31".to_string() },
        )
        .unwrap();

        assert_eq!(overview.summary.total, 1);
        assert_eq!(overview.by_class.len(), 1);
        assert_eq!(overview.by_class[0].class_id, class_id);
        assert_eq!(overview.by_day_type.len(), 1);
        assert_eq!(overview.by_day_type[0].day_type, Some(DayType::HalfDay));
    }

    #[test]
    fn empty_date_range_returns_a_valid_zero_summary() {
        let conn = setup_db();

        let overview = get_period_attendance_overview(
            &conn,
            PeriodAttendanceOverviewInput { date_from: "2099-01-01".to_string(), date_to: "2099-01-31".to_string() },
        )
        .unwrap();

        assert_eq!(overview.summary.total, 0);
        assert_eq!(overview.summary.attendance_rate, 0.0);
        assert!(overview.by_class.is_empty());
        assert!(overview.by_day_type.is_empty());
    }
}
