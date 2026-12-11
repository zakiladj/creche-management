//! Service layer for the Attendance module (Phase 11) — daily manual
//! attendance per class, plus barcode-scanner attendance reusing each
//! child's existing `registration_number`. Mirrors
//! `financial_transaction_service.rs`'s exact shape: duplicated private
//! validation helpers, a normalized `*Input` struct per command, thin
//! delegation to the repository layer.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::attendance::{
    AttendanceMethod, AttendanceRecord, AttendanceStatus, BarcodeScanOutcome, BarcodeScanResult, ChildAttendanceRow,
};
use crate::models::child::{Child, ChildStatus};
use crate::models::subscription_plan::DayType;
use crate::repositories::attendance_repository::{
    self, AttendanceListFilter, NewAttendanceRecord, UpdatedAttendanceRecord,
};
use crate::repositories::child_repository;
use crate::repositories::child_subscription_repository;
use crate::repositories::class_repository;
use crate::repositories::subscription_plan_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "ar.date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

/// Checkout thresholds (Phase 11.1), expressed as minutes since local
/// midnight — the crèche's own operational time, i.e. the host
/// machine's local time (this is a desktop app running on-site, not a
/// server, so the OS's local time *is* the crèche's time; see
/// `current_local_minutes_since_midnight`'s own doc comment).
const HALF_DAY_CHECKOUT_THRESHOLD_MINUTES: i64 = 12 * 60;
const FULL_DAY_CHECKOUT_THRESHOLD_MINUTES: i64 = 16 * 60;

/// Duplicated from `child_service`/`financial_transaction_service`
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

/// Trims a caller-supplied optional string, turning blank input into
/// `None` — duplicated from `subscription_plan_service::normalize_optional`
/// (private there), same documented tradeoff made repeatedly in this
/// project.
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

/// Duplicated from `child_service::is_in_the_future` (private there) —
/// checks `iso_date` against today's date as SQLite's own clock sees
/// it. Attendance can never be recorded for a date that has not
/// happened yet, for either manual entry or a barcode scan.
fn is_in_the_future(conn: &Connection, iso_date: &str) -> rusqlite::Result<bool> {
    conn.query_row("SELECT ?1 > date('now')", [iso_date], |row| row.get(0))
}

/// Today's date as SQLite's own clock sees it — duplicated from
/// `pdf_service::today_iso_date` (private there), same "let SQLite's
/// own clock decide 'now'" convention, no date/time crate introduced.
fn today_iso_date(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT date('now')", [], |row| row.get(0))?)
}

/// The current instant as an RFC3339 UTC timestamp, in the same shape
/// every `created_at`/`updated_at` column already uses (rule 32) — the
/// value written into `check_in_time` when a child is marked
/// PRESENT/LATE. Computed server-side so the frontend never hand-enters
/// a check-in time.
fn now_rfc3339(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| row.get(0))?)
}

/// The current instant as minutes since local midnight (Phase 11.1) —
/// "local" meaning the host machine's own local time, which *is* the
/// crèche's operational time for this offline, on-site desktop app
/// (there is no server/client timezone split to reconcile). Computed
/// as a normalized integer, never by comparing human-formatted time
/// strings: `strftime('%H'/'%M', 'now', 'localtime')` converts
/// SQLite's own UTC `now` to the host's local wall-clock time, and
/// `is_past_checkout_threshold` below compares the resulting integer
/// directly against a threshold, also expressed in minutes.
fn current_local_minutes_since_midnight(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT CAST(strftime('%H', 'now', 'localtime') AS INTEGER) * 60 \
         + CAST(strftime('%M', 'now', 'localtime') AS INTEGER)",
        [],
        |row| row.get(0),
    )?)
}

fn checkout_threshold_minutes(day_type: DayType) -> i64 {
    match day_type {
        DayType::HalfDay => HALF_DAY_CHECKOUT_THRESHOLD_MINUTES,
        DayType::FullDay => FULL_DAY_CHECKOUT_THRESHOLD_MINUTES,
    }
}

/// Pure threshold comparison, factored out of `scan_child_barcode` so
/// both the HALF_DAY (12:00) and FULL_DAY (16:00) branches can be
/// unit-tested deterministically with an explicit `current_minutes`
/// value, instead of depending on the real wall clock at test-run
/// time — no date/time-mocking dependency was introduced for this.
fn is_past_checkout_threshold(day_type: DayType, current_minutes: i64) -> bool {
    current_minutes >= checkout_threshold_minutes(day_type)
}

/// Child → Active Child Subscription → Subscription Plan → day_type
/// (Approved Business Decision #8 — never Child → Payment). Resolved
/// fresh for `date` on every call via
/// `child_subscription_repository::find_active_subscription_for_date`,
/// which is a deliberately different notion of "current" than
/// `get_current_child_subscription` (that function's own doc comment
/// explicitly disclaims resolving "the one whose date range contains
/// today" — exactly what attendance needs here, per Approved Business
/// Decision #5). `AppError::Validation` (not `AppError::NotFound`,
/// since the *child* was already resolved successfully by the caller
/// — this is about the child's subscription state, not their
/// identity) when no `ACTIVE` subscription's range covers `date`: a
/// barcode scan must never fabricate a day type.
fn resolve_day_type_for_attendance(conn: &Connection, child_id: i64, date: &str) -> Result<DayType, AppError> {
    let subscription = child_subscription_repository::find_active_subscription_for_date(conn, child_id, date)?
        .ok_or_else(|| AppError::Validation(format!("child {child_id} has no active subscription covering {date}")))?;

    let plan = subscription_plan_repository::get_subscription_plan_by_id(conn, subscription.subscription_id)?
        .ok_or_else(|| AppError::Validation(format!("subscription plan {} not found", subscription.subscription_id)))?;

    Ok(plan.day_type)
}

/// What a barcode scan should do, given today's already-existing
/// record (if any), the child's resolved `day_type`, and the current
/// local time — the full check-in/check-out state machine (Barcode
/// Rules: First Scan / Re-scan Before Threshold / Checkout / Post
/// -checkout Re-scan), factored out as a pure function so every branch
/// is directly, deterministically unit-testable.
#[derive(Debug, PartialEq, Eq)]
enum BarcodeDecision {
    /// No record for today yet — create a new PRESENT/BARCODE check-in.
    CreateCheckIn,
    /// Already checked in, at/after the checkout threshold — record
    /// checkout on the existing record (carries its id).
    RecordCheckOut(i64),
    /// Nothing to write — either still before threshold (idempotent
    /// "already checked in") or already checked out (idempotent
    /// "already checked out"). Carries the existing record's id and
    /// which of the two outcomes this is.
    NoOp(i64, BarcodeScanOutcome),
}

fn decide_barcode_scan(existing: Option<&AttendanceRecord>, day_type: DayType, current_minutes: i64) -> BarcodeDecision {
    let Some(existing) = existing else {
        return BarcodeDecision::CreateCheckIn;
    };

    if existing.check_out_time.is_some() {
        return BarcodeDecision::NoOp(existing.id, BarcodeScanOutcome::AlreadyCheckedOut);
    }

    if is_past_checkout_threshold(day_type, current_minutes) {
        BarcodeDecision::RecordCheckOut(existing.id)
    } else {
        BarcodeDecision::NoOp(existing.id, BarcodeScanOutcome::AlreadyCheckedIn)
    }
}

fn parse_status(value: &str) -> Result<AttendanceStatus, AppError> {
    AttendanceStatus::parse(value.trim()).map_err(AppError::Validation)
}

/// A status implies whether a check-in actually happened — PRESENT and
/// LATE both have a check-in moment, ABSENT and EXCUSED do not.
fn check_in_time_for_status(conn: &Connection, status: AttendanceStatus) -> Result<Option<String>, AppError> {
    match status {
        AttendanceStatus::Present | AttendanceStatus::Late => Ok(Some(now_rfc3339(conn)?)),
        AttendanceStatus::Absent | AttendanceStatus::Excused => Ok(None),
    }
}

fn load_child(conn: &Connection, child_id: i64) -> Result<Child, AppError> {
    child_repository::find_by_id(conn, child_id)?.ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

/// Rejects a child excluded from attendance tracking — archived
/// children no longer attend, and inactive children are not currently
/// enrolled, so neither may be marked present/absent/late/excused.
fn ensure_child_is_trackable(child: &Child) -> Result<(), AppError> {
    match child.status {
        ChildStatus::Archived => Err(AppError::Validation("cannot record attendance for an archived child".to_string())),
        ChildStatus::Inactive => Err(AppError::Validation("cannot record attendance for an inactive child".to_string())),
        ChildStatus::Active => Ok(()),
    }
}

fn ensure_class_exists(conn: &Connection, class_id: i64) -> Result<(), AppError> {
    class_repository::get_class_by_id(conn, class_id)?
        .ok_or_else(|| AppError::NotFound(format!("class {class_id} not found")))?;
    Ok(())
}

/// Raw input for `create_attendance`. Deliberately has no
/// `check_in_time` field — always server-computed from `status` (see
/// `check_in_time_for_status`), never accepted from the caller, the
/// same "backend-generated, never hand-entered" treatment this project
/// already gives `registration_number`/`end_date`. `method` is not a
/// field either — this command always records `MANUAL` (barcode
/// attendance goes through `scan_child_barcode` instead).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct CreateAttendanceInput {
    pub child_id: i64,
    pub class_id: Option<i64>,
    pub date: String,
    pub status: String,
    pub notes: Option<String>,
}

/// Records one child's manual attendance for one day. Rejects: an
/// unknown child, an archived/inactive child, an unknown `class_id`
/// (when provided), a malformed or future `date`, an unknown `status`,
/// and a second record for the same child+date (`AppError::Validation`
/// — the `UNIQUE(child_id, date)` index is the actual last line of
/// defense, this is just the clean, user-facing message).
pub(crate) fn create_attendance(conn: &Connection, input: CreateAttendanceInput) -> Result<ChildAttendanceRow, AppError> {
    let child = load_child(conn, input.child_id)?;
    ensure_child_is_trackable(&child)?;

    if let Some(class_id) = input.class_id {
        ensure_class_exists(conn, class_id)?;
    }

    let date = parse_iso_date("date", &input.date)?;
    if is_in_the_future(conn, &date)? {
        return Err(AppError::Validation("date cannot be in the future".to_string()));
    }

    let status = parse_status(&input.status)?;
    let notes = normalize_optional(&input.notes);

    if attendance_repository::get_attendance_for_child_and_date(conn, input.child_id, &date)?.is_some() {
        return Err(AppError::Validation("attendance is already recorded for this child on this date".to_string()));
    }

    let check_in_time = check_in_time_for_status(conn, status)?;

    let record = attendance_repository::create_attendance_record(
        conn,
        &NewAttendanceRecord {
            child_id: input.child_id,
            class_id: input.class_id,
            date,
            status,
            method: AttendanceMethod::Manual,
            check_in_time,
            notes,
        },
    )?;

    attendance_repository::get_attendance_row_by_id(conn, record.id)?
        .ok_or_else(|| AppError::NotFound(format!("attendance record {} not found", record.id)))
}

/// Raw input for `update_attendance` — an admin correction to an
/// already-recorded day. Unlike `create_attendance`, `check_in_time` IS
/// accepted here (an explicit adjustment), while `child_id`/`date`/
/// `method` remain immutable (mirrors `registration_number`'s
/// immutability through `update_child`).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct UpdateAttendanceInput {
    pub status: String,
    pub check_in_time: Option<String>,
    pub notes: Option<String>,
}

/// Overwrites an existing attendance record's status/check-in
/// time/notes. `AppError::NotFound` if `id` does not exist.
pub(crate) fn update_attendance(conn: &Connection, id: i64, input: UpdateAttendanceInput) -> Result<ChildAttendanceRow, AppError> {
    let status = parse_status(&input.status)?;
    let check_in_time = normalize_optional(&input.check_in_time);
    let notes = normalize_optional(&input.notes);

    let updated = attendance_repository::update_attendance_record(
        conn,
        id,
        &UpdatedAttendanceRecord { status, check_in_time, notes },
    )?
    .ok_or_else(|| AppError::NotFound(format!("attendance record {id} not found")))?;

    attendance_repository::get_attendance_row_by_id(conn, updated.id)?
        .ok_or_else(|| AppError::NotFound(format!("attendance record {} not found", updated.id)))
}

/// Raw input for `list_attendance`. Every field is optional; defaults
/// and limits are applied by this service, same convention as
/// `ListFinancialTransactionsInput`.
#[derive(Debug, serde::Deserialize, Default)]
pub(crate) struct ListAttendanceInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub class_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub method: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of the Attendance list — used both by the History page and
/// by the Manual Attendance page's "load today's already-marked
/// records for this class" fetch.
pub(crate) fn list_attendance(conn: &Connection, input: ListAttendanceInput) -> Result<crate::models::PagedResult<ChildAttendanceRow>, AppError> {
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

    let status = match &input.status {
        Some(raw) => Some(parse_status(raw)?),
        None => None,
    };

    let method = match &input.method {
        Some(raw) => Some(AttendanceMethod::parse(raw.trim()).map_err(AppError::Validation)?),
        None => None,
    };

    let date_from = match normalize_optional(&input.date_from) {
        Some(raw) => Some(parse_iso_date("date_from", &raw)?),
        None => None,
    };
    let date_to = match normalize_optional(&input.date_to) {
        Some(raw) => Some(parse_iso_date("date_to", &raw)?),
        None => None,
    };

    let sort_column = match normalize_optional(&input.sort_by) {
        Some(raw) => attendance_repository::resolve_sort_column(&raw)
            .ok_or_else(|| AppError::Validation(format!("unknown sort field '{raw}'")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match normalize_optional(&input.sort_direction).as_deref() {
        Some("ASC") | Some("asc") => "ASC",
        _ => DEFAULT_SORT_DIRECTION,
    };

    let filter = AttendanceListFilter {
        class_id: input.class_id,
        date_from,
        date_to,
        status,
        method,
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = attendance_repository::list_attendance(conn, &filter)?;
    Ok(crate::models::PagedResult::new(items, page, page_size, total_items))
}

/// Every attendance record a child has ever had, most recent first.
/// No existence check on `child_id` — an unknown id simply yields an
/// empty list, mirroring `child_subscription_service::list_child_subscriptions`'s
/// own convention.
pub(crate) fn get_child_attendance_history(conn: &Connection, child_id: i64) -> Result<Vec<AttendanceRecord>, AppError> {
    Ok(attendance_repository::list_attendance_history_for_child(conn, child_id)?)
}

/// Resolves a scanned `registration_number` to a child and runs the
/// full check-in/check-out state machine for today (Phase 11.1):
///
/// - No record yet → create a new `PRESENT`/`BARCODE` check-in
///   (`BarcodeScanOutcome::CheckedIn`).
/// - Already checked in, still before the active subscription's
///   plan's checkout threshold → idempotent no-op, the existing
///   record is returned unchanged (`AlreadyCheckedIn`) — never an
///   error, never a duplicate row.
/// - Already checked in, at/after the threshold → `check_out_time` is
///   set on the *same* row (`CheckedOut`).
/// - Already checked out → idempotent no-op, `check_out_time` is
///   never overwritten (`AlreadyCheckedOut`).
///
/// `AppError::NotFound` for an unknown registration number;
/// `AppError::Validation` for an archived/inactive child, or for a
/// child with no `ACTIVE` subscription covering today (a day type is
/// never fabricated — see `resolve_day_type_for_attendance`).
pub(crate) fn scan_child_barcode(conn: &Connection, registration_number: &str) -> Result<BarcodeScanResult, AppError> {
    let registration_number = registration_number.trim();
    if registration_number.is_empty() {
        return Err(AppError::Validation("registration_number is required".to_string()));
    }

    let child = child_repository::find_by_registration_number(conn, registration_number)?
        .ok_or_else(|| AppError::NotFound(format!("no child found for registration number '{registration_number}'")))?;
    ensure_child_is_trackable(&child)?;

    let today = today_iso_date(conn)?;
    let day_type = resolve_day_type_for_attendance(conn, child.id, &today)?;
    let existing = attendance_repository::get_attendance_for_child_and_date(conn, child.id, &today)?;
    let current_minutes = current_local_minutes_since_midnight(conn)?;

    let (record_id, outcome) = match decide_barcode_scan(existing.as_ref(), day_type, current_minutes) {
        BarcodeDecision::CreateCheckIn => {
            let check_in_time = now_rfc3339(conn)?;
            let record = attendance_repository::create_attendance_record(
                conn,
                &NewAttendanceRecord {
                    child_id: child.id,
                    class_id: child.class_id,
                    date: today,
                    status: AttendanceStatus::Present,
                    method: AttendanceMethod::Barcode,
                    check_in_time: Some(check_in_time),
                    notes: None,
                },
            )?;
            (record.id, BarcodeScanOutcome::CheckedIn)
        }
        BarcodeDecision::RecordCheckOut(existing_id) => {
            let check_out_time = now_rfc3339(conn)?;
            attendance_repository::record_check_out(conn, existing_id, &check_out_time)?;
            (existing_id, BarcodeScanOutcome::CheckedOut)
        }
        BarcodeDecision::NoOp(existing_id, outcome) => (existing_id, outcome),
    };

    let row = attendance_repository::get_attendance_row_by_id(conn, record_id)?
        .ok_or_else(|| AppError::NotFound(format!("attendance record {record_id} not found")))?;
    Ok(BarcodeScanResult { row, outcome })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::Gender;
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::models::subscription_plan::{SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self as child_repo, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection, last_name: &str, status: ChildStatus, class_id: Option<i64>) -> Child {
        let created = child_repo::insert_child(
            conn,
            &NewChild {
                first_name: "Ahmed".to_string(),
                last_name: last_name.to_string(),
                date_of_birth: "2020-01-01".to_string(),
                gender: Gender::Male,
                place_of_birth: None,
                enrollment_date: "2026-01-01".to_string(),
                group_name: None,
                status,
                notes: None,
                primary_phone: None,
                allergies: None,
                medical_notes: None,
                class_id,
            },
        )
        .unwrap();
        child_repo::find_by_id(conn, created.id).unwrap().unwrap()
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

    /// Gives `child_id` an `ACTIVE` child subscription, on a plan of
    /// the given `day_type`, covering an intentionally wide
    /// "2000-01-01".."2099-12-31" range — guaranteed to cover whatever
    /// the real wall-clock "today" is whenever this test suite runs,
    /// without hardcoding a specific date that could itself become
    /// stale over time (the tests calling `scan_child_barcode` rely on
    /// `today_iso_date`, which reads the real clock, not a fixed test
    /// date).
    fn create_active_subscription_for_today(conn: &mut Connection, child_id: i64, day_type: DayType) {
        let plan_id = subscription_plan_repository::create_subscription_plan(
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
        .id;

        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2000-01-01".to_string(),
                end_date: "2099-12-31".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
    }

    #[test]
    fn create_attendance_records_a_present_child_with_a_check_in_time() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);

        let row = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        )
        .unwrap();

        assert_eq!(row.status, AttendanceStatus::Present);
        assert!(row.check_in_time.is_some());
    }

    #[test]
    fn create_attendance_leaves_check_in_time_empty_for_absent() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);

        let row = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "ABSENT".to_string(),
                notes: None,
            },
        )
        .unwrap();

        assert_eq!(row.status, AttendanceStatus::Absent);
        assert!(row.check_in_time.is_none());
    }

    #[test]
    fn create_attendance_rejects_a_duplicate_for_the_same_child_and_date() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        let input = || CreateAttendanceInput {
            child_id: child.id,
            class_id: None,
            date: "2026-01-05".to_string(),
            status: "PRESENT".to_string(),
            notes: None,
        };
        create_attendance(&conn, input()).unwrap();

        let result = create_attendance(&conn, input());
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_attendance_rejects_an_archived_child() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Archived, None);

        let result = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        );
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_attendance_rejects_an_inactive_child() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Inactive, None);

        let result = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        );
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_attendance_rejects_an_unknown_child() {
        let conn = setup_db();
        let result = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: 999,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        );
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn create_attendance_rejects_a_future_date() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);

        let result = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2999-01-01".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        );
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_attendance_rejects_an_unknown_class() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);

        let result = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: Some(999),
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        );
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_attendance_overwrites_status_and_notes() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        let created = create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        )
        .unwrap();

        let updated = update_attendance(
            &conn,
            created.id,
            UpdateAttendanceInput {
                status: "LATE".to_string(),
                check_in_time: Some("2026-01-05T08:10:00.000Z".to_string()),
                notes: Some("Retard bus".to_string()),
            },
        )
        .unwrap();

        assert_eq!(updated.status, AttendanceStatus::Late);
        assert_eq!(updated.notes.as_deref(), Some("Retard bus"));
    }

    #[test]
    fn update_attendance_rejects_an_unknown_id() {
        let conn = setup_db();
        let result = update_attendance(
            &conn,
            999,
            UpdateAttendanceInput { status: "PRESENT".to_string(), check_in_time: None, notes: None },
        );
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_attendance_applies_defaults_and_returns_paged_result() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        create_attendance(
            &conn,
            CreateAttendanceInput {
                child_id: child.id,
                class_id: None,
                date: "2026-01-05".to_string(),
                status: "PRESENT".to_string(),
                notes: None,
            },
        )
        .unwrap();

        let result = list_attendance(&conn, ListAttendanceInput::default()).unwrap();
        assert_eq!(result.total_items, 1);
    }

    #[test]
    fn list_attendance_rejects_an_unknown_sort_field() {
        let conn = setup_db();
        let input = ListAttendanceInput { sort_by: Some("id; DROP TABLE attendance_records".to_string()), ..Default::default() };
        let result = list_attendance(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_child_attendance_history_is_empty_for_an_unknown_child() {
        let conn = setup_db();
        assert!(get_child_attendance_history(&conn, 999).unwrap().is_empty());
    }

    #[test]
    fn scan_child_barcode_creates_a_present_record_on_first_scan() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, Some(class_id));
        create_active_subscription_for_today(&mut conn, child.id, DayType::FullDay);

        let result = scan_child_barcode(&conn, &child.registration_number).unwrap();

        assert_eq!(result.outcome, BarcodeScanOutcome::CheckedIn);
        assert_eq!(result.row.status, AttendanceStatus::Present);
        assert_eq!(result.row.method, AttendanceMethod::Barcode);
        assert_eq!(result.row.class_id, Some(class_id));
        assert!(result.row.check_in_time.is_some());
        assert!(result.row.check_out_time.is_none());
    }

    #[test]
    fn scan_child_barcode_returns_the_same_record_on_a_second_scan_the_same_day() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        create_active_subscription_for_today(&mut conn, child.id, DayType::FullDay);

        let first = scan_child_barcode(&conn, &child.registration_number).unwrap();
        let second = scan_child_barcode(&conn, &child.registration_number).unwrap();

        assert_eq!(first.row.id, second.row.id);
    }

    #[test]
    fn scan_child_barcode_never_creates_a_second_row_for_the_same_child_and_date() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        create_active_subscription_for_today(&mut conn, child.id, DayType::FullDay);

        scan_child_barcode(&conn, &child.registration_number).unwrap();
        scan_child_barcode(&conn, &child.registration_number).unwrap();
        scan_child_barcode(&conn, &child.registration_number).unwrap();

        let history = attendance_repository::list_attendance_history_for_child(&conn, child.id).unwrap();
        assert_eq!(history.len(), 1, "a barcode scan must never create a second row for the same child and date");
    }

    #[test]
    fn scan_child_barcode_after_checkout_is_idempotent_and_never_overwrites_the_checkout_time() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        create_active_subscription_for_today(&mut conn, child.id, DayType::FullDay);

        let first = scan_child_barcode(&conn, &child.registration_number).unwrap();
        // Seed an explicit checkout directly through the repository —
        // sidesteps depending on the real wall clock crossing the
        // FULL_DAY 16:00 threshold at test-run time (that threshold
        // decision is already covered deterministically by
        // `is_past_checkout_threshold`'s own unit tests below).
        attendance_repository::record_check_out(&conn, first.row.id, "2026-01-01T09:00:00.000Z").unwrap();

        let second = scan_child_barcode(&conn, &child.registration_number).unwrap();

        assert_eq!(second.outcome, BarcodeScanOutcome::AlreadyCheckedOut);
        assert_eq!(second.row.id, first.row.id);
        assert_eq!(second.row.check_out_time.as_deref(), Some("2026-01-01T09:00:00.000Z"));
    }

    #[test]
    fn scan_child_barcode_rejects_an_unknown_registration_number() {
        let conn = setup_db();
        let result = scan_child_barcode(&conn, "CRE-2026-9999");
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn scan_child_barcode_rejects_an_archived_child() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Archived, None);

        let result = scan_child_barcode(&conn, &child.registration_number);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn scan_child_barcode_rejects_a_child_with_no_active_subscription() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        // Deliberately no subscription created for this child.

        let result = scan_child_barcode(&conn, &child.registration_number);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn scan_child_barcode_rejects_a_child_whose_subscription_does_not_cover_today() {
        let mut conn = setup_db();
        let child = create_test_child(&mut conn, "Doe", ChildStatus::Active, None);
        let plan_id = subscription_plan_repository::create_subscription_plan(
            &conn,
            &NewSubscriptionPlan {
                title: "Abonnement Expiré".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 8000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id;
        child_subscription_repository::create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id: child.id,
                subscription_id: plan_id,
                start_date: "2000-01-01".to_string(),
                end_date: "2000-01-31".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        let result = scan_child_barcode(&conn, &child.registration_number);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    // --- Pure barcode decision tests (requirements #8-#12) ---
    //
    // `decide_barcode_scan`/`is_past_checkout_threshold` take
    // `current_minutes` as an explicit parameter rather than reading
    // the real clock, so both the before-threshold and
    // at/after-threshold branches for HALF_DAY (12:00) and FULL_DAY
    // (16:00) can be asserted deterministically here, regardless of
    // what the real wall-clock time happens to be when this test
    // suite actually runs.

    #[test]
    fn is_past_checkout_threshold_half_day_before_noon_is_false() {
        assert!(!is_past_checkout_threshold(DayType::HalfDay, 11 * 60 + 59));
    }

    #[test]
    fn is_past_checkout_threshold_half_day_at_or_after_noon_is_true() {
        assert!(is_past_checkout_threshold(DayType::HalfDay, 12 * 60));
        assert!(is_past_checkout_threshold(DayType::HalfDay, 13 * 60));
    }

    #[test]
    fn is_past_checkout_threshold_full_day_before_four_pm_is_false() {
        assert!(!is_past_checkout_threshold(DayType::FullDay, 15 * 60 + 59));
    }

    #[test]
    fn is_past_checkout_threshold_full_day_at_or_after_four_pm_is_true() {
        assert!(is_past_checkout_threshold(DayType::FullDay, 16 * 60));
        assert!(is_past_checkout_threshold(DayType::FullDay, 23 * 60));
    }

    fn sample_present_record(id: i64, check_out_time: Option<&str>) -> AttendanceRecord {
        AttendanceRecord {
            id,
            child_id: 1,
            class_id: None,
            date: "2026-01-05".to_string(),
            status: AttendanceStatus::Present,
            method: AttendanceMethod::Barcode,
            check_in_time: Some("2026-01-05T08:00:00.000Z".to_string()),
            check_out_time: check_out_time.map(str::to_string),
            notes: None,
            created_by: None,
            updated_by: None,
            created_at: "2026-01-05T08:00:00.000Z".to_string(),
            updated_at: "2026-01-05T08:00:00.000Z".to_string(),
        }
    }

    #[test]
    fn decide_barcode_scan_creates_check_in_when_no_record_exists() {
        let decision = decide_barcode_scan(None, DayType::FullDay, 10 * 60);
        assert_eq!(decision, BarcodeDecision::CreateCheckIn);
    }

    #[test]
    fn decide_barcode_scan_is_a_no_op_before_the_half_day_threshold() {
        let record = sample_present_record(42, None);
        let decision = decide_barcode_scan(Some(&record), DayType::HalfDay, 11 * 60);
        assert_eq!(decision, BarcodeDecision::NoOp(42, BarcodeScanOutcome::AlreadyCheckedIn));
    }

    #[test]
    fn decide_barcode_scan_records_checkout_at_the_half_day_threshold() {
        let record = sample_present_record(42, None);
        let decision = decide_barcode_scan(Some(&record), DayType::HalfDay, 12 * 60);
        assert_eq!(decision, BarcodeDecision::RecordCheckOut(42));
    }

    #[test]
    fn decide_barcode_scan_is_a_no_op_before_the_full_day_threshold() {
        let record = sample_present_record(42, None);
        let decision = decide_barcode_scan(Some(&record), DayType::FullDay, 15 * 60);
        assert_eq!(decision, BarcodeDecision::NoOp(42, BarcodeScanOutcome::AlreadyCheckedIn));
    }

    #[test]
    fn decide_barcode_scan_records_checkout_at_the_full_day_threshold() {
        let record = sample_present_record(42, None);
        let decision = decide_barcode_scan(Some(&record), DayType::FullDay, 16 * 60);
        assert_eq!(decision, BarcodeDecision::RecordCheckOut(42));
    }

    #[test]
    fn decide_barcode_scan_is_a_no_op_once_already_checked_out_regardless_of_time() {
        let record = sample_present_record(42, Some("2026-01-05T16:05:00.000Z"));
        let decision = decide_barcode_scan(Some(&record), DayType::FullDay, 20 * 60);
        assert_eq!(decision, BarcodeDecision::NoOp(42, BarcodeScanOutcome::AlreadyCheckedOut));
    }
}
