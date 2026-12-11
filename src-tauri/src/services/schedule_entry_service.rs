//! Service layer for the Weekly Class Scheduling Foundation (Phase
//! 13.1) — owns all business validation (rule 35): field format
//! checks, `class_id`/`employee_id` existence + the responsible
//! employee's `ACTIVE` status, and the conflict-detection rule (two
//! entries conflict when their time ranges overlap on the same date
//! and either share the same `class_id` or the same `employee_id`;
//! adjacent slots are allowed). Mirrors `attendance_service.rs`'s
//! exact shape.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::employee::EmployeeStatus;
use crate::models::schedule_entry::{ScheduleEntry, ScheduleEntryRow};
use crate::repositories::employee_repository;
use crate::repositories::class_repository;
use crate::repositories::schedule_entry_repository::{self, NewScheduleEntry, ScheduleEntryListFilter, UpdatedScheduleEntry};

const MAX_ACTIVITY_NAME_LENGTH: usize = 150;
const MAX_NOTE_LENGTH: usize = 1000;

/// Exact text returned when a candidate time range overlaps an
/// existing entry for the *same class* — internal, English, per rule
/// 5; the frontend maps this to the French-facing "Conflit d'horaire
/// pour cette classe." (rule 54's own "frontend translates known
/// backend validation text" convention, same as every other feature).
pub(crate) const CLASS_CONFLICT_MESSAGE: &str = "a schedule conflict exists for this class at this date and time";
/// Exact text for the *same employee* half of the same rule — the
/// frontend maps this to "Cet employé est déjà affecté à une autre
/// activité sur ce créneau."
pub(crate) const EMPLOYEE_CONFLICT_MESSAGE: &str = "this employee already has a conflicting activity at this date and time";

/// Duplicated from `attendance_service.rs`/every other report service
/// (private in each, each file off-limits to modify this phase) —
/// same documented tradeoff repeated again.
fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

/// Duplicated from `attendance_service.rs::parse_iso_date` — format
/// validation only (`YYYY-MM-DD`, real calendar date).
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

/// This project's first validated `HH:MM` time-of-day parser — no
/// existing precedent to duplicate from (the survey ahead of this
/// phase confirmed `attendance_records.check_in_time`/`check_out_time`
/// are RFC3339 timestamps, not a user-entered time-of-day). Zero
/// -padded 24-hour format only (`"9:00"` is rejected, `"09:00"` is
/// not) — this is also the exact format stored and compared with
/// plain `<`/`>` in the conflict query, so the stored value must
/// always sort correctly as text.
fn parse_time_hhmm(field_name: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    let invalid = || AppError::Validation(format!("{field_name} must be a valid time (HH:MM)"));

    let bytes = value.as_bytes();
    if value.len() != 5 || bytes[2] != b':' {
        return Err(invalid());
    }

    let hour: u32 = value[0..2].parse().map_err(|_| invalid())?;
    let minute: u32 = value[3..5].parse().map_err(|_| invalid())?;

    if hour > 23 || minute > 59 {
        return Err(invalid());
    }

    Ok(value.to_string())
}

fn validate_class_exists(conn: &Connection, class_id: i64) -> Result<(), AppError> {
    class_repository::get_class_by_id(conn, class_id)?.ok_or_else(|| AppError::Validation("class not found".to_string()))?;
    Ok(())
}

/// Mirrors `class_service::validate_teacher`'s own three-step shape
/// (existence, then a status check) minus the `employee_type ==
/// TEACHER` restriction — a daycare activity may reasonably be run by
/// any active staff member, not only a teacher (per this phase's own
/// explicit "do not introduce employee role assumptions unless
/// existing domain supports them" instruction).
fn validate_responsible_employee(conn: &Connection, employee_id: i64) -> Result<(), AppError> {
    let employee = employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::Validation("responsible employee not found".to_string()))?;

    if employee.status != EmployeeStatus::Active {
        return Err(AppError::Validation("responsible employee must be ACTIVE".to_string()));
    }

    Ok(())
}

struct ValidatedFields {
    activity_name: String,
    schedule_date: String,
    start_time: String,
    end_time: String,
    note: Option<String>,
}

fn validate_fields(activity_name: &str, schedule_date: &str, start_time: &str, end_time: &str, note: &Option<String>) -> Result<ValidatedFields, AppError> {
    let activity_name = require_non_empty("activity_name", activity_name)?;
    if activity_name.len() > MAX_ACTIVITY_NAME_LENGTH {
        return Err(AppError::Validation(format!("activity_name must not exceed {MAX_ACTIVITY_NAME_LENGTH} characters")));
    }

    let schedule_date = parse_iso_date("schedule_date", schedule_date)?;
    let start_time = parse_time_hhmm("start_time", start_time)?;
    let end_time = parse_time_hhmm("end_time", end_time)?;

    if start_time >= end_time {
        return Err(AppError::Validation("start_time must be before end_time".to_string()));
    }

    let note = normalize_optional(note);
    if let Some(note) = &note {
        if note.len() > MAX_NOTE_LENGTH {
            return Err(AppError::Validation(format!("note must not exceed {MAX_NOTE_LENGTH} characters")));
        }
    }

    Ok(ValidatedFields { activity_name, schedule_date, start_time, end_time, note })
}

/// Checks the conflict rule and returns the specific, consistently
/// -worded `AppError::Validation` the frontend maps to French — class
/// conflicts are reported before employee conflicts when an entry
/// happens to trip both at once (both are real; this is just a stable
/// choice of which single message wins, not a priority judgment).
fn check_for_conflicts(
    conn: &Connection,
    class_id: i64,
    employee_id: i64,
    schedule_date: &str,
    start_time: &str,
    end_time: &str,
    exclude_id: Option<i64>,
) -> Result<(), AppError> {
    let conflicts = schedule_entry_repository::find_conflicting_entries(conn, class_id, employee_id, schedule_date, start_time, end_time, exclude_id)?;

    if conflicts.iter().any(|entry| entry.class_id == class_id) {
        return Err(AppError::Validation(CLASS_CONFLICT_MESSAGE.to_string()));
    }
    if conflicts.iter().any(|entry| entry.employee_id == employee_id) {
        return Err(AppError::Validation(EMPLOYEE_CONFLICT_MESSAGE.to_string()));
    }

    Ok(())
}

/// Raw input for `create_schedule_entry` — every field as supplied by
/// the frontend form, unvalidated until this function runs.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct CreateScheduleEntryInput {
    pub class_id: i64,
    pub employee_id: i64,
    pub activity_name: String,
    pub schedule_date: String,
    pub start_time: String,
    pub end_time: String,
    pub note: Option<String>,
}

pub(crate) fn create_schedule_entry(conn: &Connection, input: CreateScheduleEntryInput) -> Result<ScheduleEntry, AppError> {
    validate_class_exists(conn, input.class_id)?;
    validate_responsible_employee(conn, input.employee_id)?;
    let fields = validate_fields(&input.activity_name, &input.schedule_date, &input.start_time, &input.end_time, &input.note)?;
    check_for_conflicts(conn, input.class_id, input.employee_id, &fields.schedule_date, &fields.start_time, &fields.end_time, None)?;

    let entry = schedule_entry_repository::create_schedule_entry(
        conn,
        &NewScheduleEntry {
            class_id: input.class_id,
            employee_id: input.employee_id,
            activity_name: fields.activity_name,
            schedule_date: fields.schedule_date,
            start_time: fields.start_time,
            end_time: fields.end_time,
            note: fields.note,
        },
    )?;
    Ok(entry)
}

/// Raw input for `update_schedule_entry` — same shape as create;
/// every field is editable (see `UpdatedScheduleEntry`'s own doc
/// comment).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct UpdateScheduleEntryInput {
    pub class_id: i64,
    pub employee_id: i64,
    pub activity_name: String,
    pub schedule_date: String,
    pub start_time: String,
    pub end_time: String,
    pub note: Option<String>,
}

/// Updates `id`. The conflict check excludes `id` itself (an entry
/// must never conflict with its own, unmodified-or-not, time range).
pub(crate) fn update_schedule_entry(conn: &Connection, id: i64, input: UpdateScheduleEntryInput) -> Result<ScheduleEntry, AppError> {
    validate_class_exists(conn, input.class_id)?;
    validate_responsible_employee(conn, input.employee_id)?;
    let fields = validate_fields(&input.activity_name, &input.schedule_date, &input.start_time, &input.end_time, &input.note)?;
    check_for_conflicts(conn, input.class_id, input.employee_id, &fields.schedule_date, &fields.start_time, &fields.end_time, Some(id))?;

    let entry = schedule_entry_repository::update_schedule_entry(
        conn,
        id,
        &UpdatedScheduleEntry {
            class_id: input.class_id,
            employee_id: input.employee_id,
            activity_name: fields.activity_name,
            schedule_date: fields.schedule_date,
            start_time: fields.start_time,
            end_time: fields.end_time,
            note: fields.note,
        },
    )?
    .ok_or_else(|| AppError::NotFound(format!("schedule entry {id} not found")))?;
    Ok(entry)
}

/// Purely additive (Phase 16.2) — a thin pass-through read used only
/// to build a human-readable audit label *before* a delete removes
/// the row. No existing function was changed to add this.
pub(crate) fn get_schedule_entry(conn: &Connection, id: i64) -> Result<Option<ScheduleEntry>, AppError> {
    Ok(schedule_entry_repository::get_schedule_entry_by_id(conn, id)?)
}

/// Deletes exactly one schedule entry — no cascade to any other
/// module's data (there is nothing for this table to cascade to).
pub(crate) fn delete_schedule_entry(conn: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = schedule_entry_repository::delete_schedule_entry(conn, id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("schedule entry {id} not found")));
    }
    Ok(())
}

/// Raw input for `list_schedule_entries` — `date_from`/`date_to` are
/// both mandatory (the weekly view always has a concrete selected
/// week; there is no sensible "list everything" default for a table
/// designed to be queried one week at a time).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ListScheduleEntriesInput {
    pub date_from: String,
    pub date_to: String,
    pub class_id: Option<i64>,
    pub employee_id: Option<i64>,
}

pub(crate) fn list_schedule_entries(conn: &Connection, input: ListScheduleEntriesInput) -> Result<Vec<ScheduleEntryRow>, AppError> {
    let date_from = parse_iso_date("date_from", &input.date_from)?;
    let date_to = parse_iso_date("date_to", &input.date_to)?;
    if date_from > date_to {
        return Err(AppError::Validation("date_from must not be after date_to".to_string()));
    }

    let items = schedule_entry_repository::list_schedule_entries(
        conn,
        &ScheduleEntryListFilter { date_from, date_to, class_id: input.class_id, employee_id: input.employee_id },
    )?;
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::employee::EmployeeType;
    use crate::repositories::class_repository::NewClass;
    use crate::repositories::employee_repository::NewEmployee;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_employee(conn: &Connection, status: EmployeeStatus) -> i64 {
        let employee = employee_repository::create_employee(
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
        .unwrap();

        if status == EmployeeStatus::Inactive {
            employee_repository::update_employee(
                conn,
                employee.id,
                &employee_repository::UpdatedEmployee {
                    first_name: employee.first_name.clone(),
                    last_name: employee.last_name.clone(),
                    phone: employee.phone.clone(),
                    secondary_phone: None,
                    email: None,
                    address: None,
                    employee_type: EmployeeType::Teacher,
                    status: EmployeeStatus::Inactive,
                    barcode_code: None,
                    salary: None,
                    level: None,
                    hire_date: None,
                },
            )
            .unwrap();
        }

        employee.id
    }

    fn create_test_class(conn: &Connection, teacher_id: i64) -> i64 {
        class_repository::create_class(
            conn,
            &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() },
        )
        .unwrap()
        .id
    }

    fn valid_input(class_id: i64, employee_id: i64) -> CreateScheduleEntryInput {
        CreateScheduleEntryInput {
            class_id,
            employee_id,
            activity_name: "Dessin".to_string(),
            schedule_date: "2026-03-02".to_string(),
            start_time: "09:00".to_string(),
            end_time: "10:00".to_string(),
            note: None,
        }
    }

    fn valid_update_input(class_id: i64, employee_id: i64) -> UpdateScheduleEntryInput {
        UpdateScheduleEntryInput {
            class_id,
            employee_id,
            activity_name: "Dessin".to_string(),
            schedule_date: "2026-03-02".to_string(),
            start_time: "09:00".to_string(),
            end_time: "10:00".to_string(),
            note: None,
        }
    }

    #[test]
    fn creates_a_valid_schedule_entry() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let entry = create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        assert_eq!(entry.activity_name, "Dessin");
        assert_eq!(entry.start_time, "09:00");
    }

    #[test]
    fn rejects_an_empty_activity_name() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { activity_name: "   ".to_string(), ..valid_input(class_id, employee_id) });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_invalid_date() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { schedule_date: "02/03/2026".to_string(), ..valid_input(class_id, employee_id) });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_invalid_start_time() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "25:00".to_string(), ..valid_input(class_id, employee_id) });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_invalid_end_time() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { end_time: "9:00".to_string(), ..valid_input(class_id, employee_id) });

        assert!(matches!(result, Err(AppError::Validation(_))), "non-zero-padded time must be rejected");
    }

    #[test]
    fn rejects_start_time_at_or_after_end_time() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let equal = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "10:00".to_string(), end_time: "10:00".to_string(), ..valid_input(class_id, employee_id) });
        assert!(matches!(equal, Err(AppError::Validation(_))));

        let reversed = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "11:00".to_string(), end_time: "10:00".to_string(), ..valid_input(class_id, employee_id) });
        assert!(matches!(reversed, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_missing_class() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);

        let result = create_schedule_entry(&conn, valid_input(999, employee_id));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_missing_employee() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let result = create_schedule_entry(&conn, valid_input(class_id, 999));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_inactive_employee() {
        let conn = setup_db();
        let active_employee = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, active_employee);
        let inactive_employee = create_test_employee(&conn, EmployeeStatus::Inactive);

        let result = create_schedule_entry(&conn, valid_input(class_id, inactive_employee));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_same_class_overlap() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        let other_employee = create_test_employee(&conn, EmployeeStatus::Active);
        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "09:30".to_string(), end_time: "10:30".to_string(), ..valid_input(class_id, other_employee) });

        match result {
            Err(AppError::Validation(message)) => assert_eq!(message, CLASS_CONFLICT_MESSAGE),
            other => panic!("expected a class-conflict validation error, got {other:?}"),
        }
    }

    #[test]
    fn rejects_a_same_employee_overlap() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_a, employee_id)).unwrap();

        let class_b = create_test_class(&conn, employee_id);
        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "09:30".to_string(), end_time: "10:30".to_string(), ..valid_input(class_b, employee_id) });

        match result {
            Err(AppError::Validation(message)) => assert_eq!(message, EMPLOYEE_CONFLICT_MESSAGE),
            other => panic!("expected an employee-conflict validation error, got {other:?}"),
        }
    }

    #[test]
    fn allows_adjacent_same_class_slots() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        let other_employee = create_test_employee(&conn, EmployeeStatus::Active);
        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "10:00".to_string(), end_time: "11:00".to_string(), ..valid_input(class_id, other_employee) });

        assert!(result.is_ok(), "adjacent same-class slots must be allowed: {result:?}");
    }

    #[test]
    fn allows_adjacent_same_employee_slots() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_a, employee_id)).unwrap();

        let class_b = create_test_class(&conn, employee_id);
        let result = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "10:00".to_string(), end_time: "11:00".to_string(), ..valid_input(class_b, employee_id) });

        assert!(result.is_ok(), "adjacent same-employee slots must be allowed: {result:?}");
    }

    #[test]
    fn allows_different_classes_same_time_when_employees_differ() {
        let conn = setup_db();
        let employee_a = create_test_employee(&conn, EmployeeStatus::Active);
        let employee_b = create_test_employee(&conn, EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_a);
        let class_b = create_test_class(&conn, employee_b);
        create_schedule_entry(&conn, valid_input(class_a, employee_a)).unwrap();

        let result = create_schedule_entry(&conn, valid_input(class_b, employee_b));

        assert!(result.is_ok(), "different classes, different employees, same time must be allowed: {result:?}");
    }

    #[test]
    fn rejects_the_same_employee_across_different_classes_at_the_same_time() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_id);
        let class_b = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_a, employee_id)).unwrap();

        let result = create_schedule_entry(&conn, valid_input(class_b, employee_id));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_excludes_itself_from_conflict_detection() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        let entry = create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        // Re-saving the exact same entry (e.g. only changing the note) must not conflict with itself.
        let result = update_schedule_entry(&conn, entry.id, UpdateScheduleEntryInput { note: Some("Nouvelle note".to_string()), ..valid_update_input(class_id, employee_id) });

        assert!(result.is_ok(), "an entry must never conflict with its own unchanged time range: {result:?}");
    }

    #[test]
    fn update_causing_a_new_conflict_is_rejected() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();
        let other_employee = create_test_employee(&conn, EmployeeStatus::Active);
        let second = create_schedule_entry(&conn, CreateScheduleEntryInput { start_time: "11:00".to_string(), end_time: "12:00".to_string(), ..valid_input(class_id, other_employee) }).unwrap();

        // Moving the second entry to overlap the first must be rejected.
        let result = update_schedule_entry(&conn, second.id, UpdateScheduleEntryInput { start_time: "09:30".to_string(), end_time: "10:30".to_string(), ..valid_update_input(class_id, other_employee) });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_schedule_entries_rejects_an_inverted_range() {
        let conn = setup_db();

        let result = list_schedule_entries(&conn, ListScheduleEntriesInput { date_from: "2026-03-08".to_string(), date_to: "2026-03-02".to_string(), class_id: None, employee_id: None });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_schedule_entries_empty_week_is_safe() {
        let conn = setup_db();

        let result = list_schedule_entries(&conn, ListScheduleEntriesInput { date_from: "2026-03-02".to_string(), date_to: "2026-03-08".to_string(), class_id: None, employee_id: None }).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn delete_only_removes_the_selected_entry() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        let entry = create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        delete_schedule_entry(&conn, entry.id).unwrap();

        let result = delete_schedule_entry(&conn, entry.id);
        assert!(matches!(result, Err(AppError::NotFound(_))), "deleting an already-deleted entry must be a clean NotFound, not a silent success");
    }

    #[test]
    fn existing_classes_and_employees_modules_are_unaffected() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, valid_input(class_id, employee_id)).unwrap();

        // A class/employee referenced by a schedule entry remains fully readable and unaffected.
        let class = class_repository::get_class_by_id(&conn, class_id).unwrap().unwrap();
        assert_eq!(class.id, class_id);
        let employee = employee_repository::get_employee_by_id(&conn, employee_id).unwrap().unwrap();
        assert_eq!(employee.id, employee_id);
    }
}
