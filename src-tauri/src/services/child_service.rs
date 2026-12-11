use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::child::{Child, ChildStatus, Gender};
use crate::models::dashboard::DashboardStats;
use crate::models::PagedResult;
use crate::repositories::child_repository::{self, ChildListFilter, NewChild, UpdatedChild};
use crate::repositories::class_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "last_name";
const DEFAULT_SORT_DIRECTION: &str = "ASC";

const MAX_PHONE_LENGTH: usize = 30;
const MAX_ALLERGIES_LENGTH: usize = 1000;
const MAX_MEDICAL_NOTES_LENGTH: usize = 2000;

/// Raw input for `create_child`. `registration_number` is deliberately
/// absent — the backend always generates it. `class_id` (Phase 10.3) is
/// optional — a new child may be left unassigned ("Aucune classe
/// affectée"), the normal, expected state.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateChildInput {
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: String,
    pub gender: String,
    pub place_of_birth: Option<String>,
    pub enrollment_date: String,
    pub group_name: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
    pub primary_phone: Option<String>,
    pub allergies: Option<String>,
    pub medical_notes: Option<String>,
    pub class_id: Option<i64>,
}

/// Raw input for `update_child`. Mirrors `CreateChildInput` (same domain
/// rules apply), minus `id`/`created_at`/`registration_number` — none of
/// which the frontend is allowed to change.
#[derive(Debug, Deserialize)]
pub(crate) struct UpdateChildInput {
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: String,
    pub gender: String,
    pub place_of_birth: Option<String>,
    pub enrollment_date: String,
    pub group_name: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub primary_phone: Option<String>,
    pub allergies: Option<String>,
    pub medical_notes: Option<String>,
    pub class_id: Option<i64>,
}

/// Raw input for `list_children`. Every field is optional; defaults and
/// limits are applied by this service.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListChildrenInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub status: Option<String>,
    pub group_name: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

/// Trims a caller-supplied optional string, turning blank input into `None`.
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

/// Validates a free-text optional field's length only (used for `allergies`
/// and `medical_notes`, which are otherwise unrestricted free text). Never
/// includes the field's own value in an error message — these two fields
/// are sensitive and must never be logged or echoed back.
fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Basic, deliberately permissive phone validation: a reasonable length and
/// a safe character set (digits, spaces, `+`, `-`, parentheses), so
/// practical formats like "0550 00 00 00", "+213 550 00 00 00" or
/// "043 00 00 00" are all accepted. Not restricted to any single country's
/// numbering plan.
fn validate_phone(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();

    if trimmed.chars().count() > MAX_PHONE_LENGTH {
        return Err(AppError::Validation(format!(
            "primary_phone must not exceed {MAX_PHONE_LENGTH} characters"
        )));
    }

    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let only_allowed_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')'));

    if !has_digit || !only_allowed_chars {
        return Err(AppError::Validation(
            "primary_phone contains invalid characters".to_string(),
        ));
    }

    Ok(trimmed.to_string())
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Validates that `value` is a real calendar date in `YYYY-MM-DD` format.
/// Self-contained (no date/time crate): checks the shape, then the
/// day-of-month against a per-month table, accounting for leap years.
fn parse_iso_date(field_name: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    let invalid = || {
        AppError::Validation(format!(
            "{field_name} must be a valid ISO date (YYYY-MM-DD)"
        ))
    };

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

    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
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

/// Checks `date_of_birth` against today's date (as SQLite's own clock sees
/// it), since ISO date strings compare correctly as plain text.
fn is_in_the_future(conn: &Connection, iso_date: &str) -> rusqlite::Result<bool> {
    conn.query_row("SELECT ?1 > date('now')", [iso_date], |row| row.get(0))
}

/// The core business rule this phase introduced: "cannot assign a child
/// to a full class." Validates that `class_id` refers to an existing
/// class with at least one free place *right now*. Must only be called
/// when this is a genuine **new** assignment — the caller is
/// responsible for skipping this check when the child is already
/// occupying a spot in this exact class (e.g. an unrelated field
/// update that leaves `class_id` unchanged), since the count here
/// reflects the database as it currently stands, before this change is
/// applied. Mirrors `class_service::validate_teacher`'s own
/// cross-entity-read pattern (reading `class_repository`/
/// `child_repository::count_children_in_class` directly rather than
/// duplicating their queries).
fn validate_class_has_room(conn: &Connection, class_id: i64) -> Result<(), AppError> {
    let class = class_repository::get_class_by_id(conn, class_id)?
        .ok_or_else(|| AppError::Validation("class not found".to_string()))?;

    let current_count = child_repository::count_children_in_class(conn, class_id)?;

    if current_count >= class.capacity {
        return Err(AppError::Validation(format!(
            "class '{}' is full ({current_count}/{})",
            class.name, class.capacity
        )));
    }

    Ok(())
}

struct ValidatedChildFields {
    first_name: String,
    last_name: String,
    date_of_birth: String,
    gender: Gender,
    place_of_birth: Option<String>,
    enrollment_date: String,
    group_name: Option<String>,
    notes: Option<String>,
    primary_phone: Option<String>,
    allergies: Option<String>,
    medical_notes: Option<String>,
}

/// Runs the domain validation shared by create and update: required
/// fields, ISO date format/calendar validity, birth date not in the
/// future, a recognized gender, and the optional contact/medical fields
/// (phone character set/length, allergies/medical notes max length).
#[allow(clippy::too_many_arguments)]
fn validate_common_fields(
    conn: &Connection,
    first_name: &str,
    last_name: &str,
    date_of_birth: &str,
    gender: &str,
    place_of_birth: &Option<String>,
    enrollment_date: &str,
    group_name: &Option<String>,
    notes: &Option<String>,
    primary_phone: &Option<String>,
    allergies: &Option<String>,
    medical_notes: &Option<String>,
) -> Result<ValidatedChildFields, AppError> {
    let first_name = require_non_empty("first_name", first_name)?;
    let last_name = require_non_empty("last_name", last_name)?;
    let date_of_birth = parse_iso_date("date_of_birth", date_of_birth)?;
    let enrollment_date = parse_iso_date("enrollment_date", enrollment_date)?;

    if is_in_the_future(conn, &date_of_birth)? {
        return Err(AppError::Validation(
            "date_of_birth cannot be in the future".to_string(),
        ));
    }

    let gender = Gender::parse(gender).map_err(AppError::Validation)?;

    let primary_phone = match normalize_optional(primary_phone) {
        Some(raw) => Some(validate_phone(&raw)?),
        None => None,
    };
    let allergies = match normalize_optional(allergies) {
        Some(raw) => Some(validate_max_length("allergies", &raw, MAX_ALLERGIES_LENGTH)?),
        None => None,
    };
    let medical_notes = match normalize_optional(medical_notes) {
        Some(raw) => Some(validate_max_length(
            "medical_notes",
            &raw,
            MAX_MEDICAL_NOTES_LENGTH,
        )?),
        None => None,
    };

    Ok(ValidatedChildFields {
        first_name,
        last_name,
        date_of_birth,
        gender,
        place_of_birth: normalize_optional(place_of_birth),
        enrollment_date,
        group_name: normalize_optional(group_name),
        notes: normalize_optional(notes),
        primary_phone,
        allergies,
        medical_notes,
    })
}

/// Validates `input`, generates a registration number, and inserts the new
/// child. `status` defaults to `ACTIVE` when not supplied.
pub(crate) fn create_child(conn: &mut Connection, input: CreateChildInput) -> Result<Child, AppError> {
    let status = match &input.status {
        Some(raw) => ChildStatus::parse(raw).map_err(AppError::Validation)?,
        None => ChildStatus::Active,
    };

    let fields = {
        // Immutable borrow of `conn` for validation, released before the
        // mutable borrow needed by `insert_child`'s transaction.
        let conn_ref: &Connection = conn;
        validate_common_fields(
            conn_ref,
            &input.first_name,
            &input.last_name,
            &input.date_of_birth,
            &input.gender,
            &input.place_of_birth,
            &input.enrollment_date,
            &input.group_name,
            &input.notes,
            &input.primary_phone,
            &input.allergies,
            &input.medical_notes,
        )?
    };

    // A brand-new child has no prior assignment, so any `class_id` here
    // is by definition a genuine new assignment — always validated.
    if let Some(class_id) = input.class_id {
        let conn_ref: &Connection = conn;
        validate_class_has_room(conn_ref, class_id)?;
    }

    let new_child = NewChild {
        first_name: fields.first_name,
        last_name: fields.last_name,
        date_of_birth: fields.date_of_birth,
        gender: fields.gender,
        place_of_birth: fields.place_of_birth,
        enrollment_date: fields.enrollment_date,
        group_name: fields.group_name,
        status,
        notes: fields.notes,
        primary_phone: fields.primary_phone,
        allergies: fields.allergies,
        medical_notes: fields.medical_notes,
        class_id: input.class_id,
    };

    Ok(child_repository::insert_child(conn, &new_child)?)
}

/// Fetches a child by id, returning `AppError::NotFound` if it does not exist.
pub(crate) fn get_child(conn: &Connection, id: i64) -> Result<Child, AppError> {
    child_repository::find_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("child {id} not found")))
}

/// Validates `input` with the same rules as creation and overwrites the
/// child's editable fields. Never creates a new row: an unknown `id`
/// yields `AppError::NotFound`.
///
/// `class_id` capacity validation only runs when this update is a
/// **genuine new assignment** — the existing child is fetched first
/// specifically to compare `existing.class_id` against `input.class_id`:
/// unchanged (including staying `None`, or staying in the same class)
/// skips the check entirely (an already-occupied spot is never
/// double-counted against its own class's capacity), and clearing it to
/// `None` also skips the check (freeing a spot never needs validation).
/// Only a transition to a genuinely different `Some(class_id)` is
/// validated — this is what lets an otherwise-unrelated field edit on a
/// child already sitting in an exactly-full class continue to succeed.
pub(crate) fn update_child(
    conn: &Connection,
    id: i64,
    input: UpdateChildInput,
) -> Result<Child, AppError> {
    let existing = child_repository::find_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("child {id} not found")))?;

    let status = ChildStatus::parse(&input.status).map_err(AppError::Validation)?;

    let fields = validate_common_fields(
        conn,
        &input.first_name,
        &input.last_name,
        &input.date_of_birth,
        &input.gender,
        &input.place_of_birth,
        &input.enrollment_date,
        &input.group_name,
        &input.notes,
        &input.primary_phone,
        &input.allergies,
        &input.medical_notes,
    )?;

    if let Some(class_id) = input.class_id {
        if existing.class_id != Some(class_id) {
            validate_class_has_room(conn, class_id)?;
        }
    }

    let updated = UpdatedChild {
        first_name: fields.first_name,
        last_name: fields.last_name,
        date_of_birth: fields.date_of_birth,
        gender: fields.gender,
        place_of_birth: fields.place_of_birth,
        enrollment_date: fields.enrollment_date,
        group_name: fields.group_name,
        status,
        notes: fields.notes,
        primary_phone: fields.primary_phone,
        allergies: fields.allergies,
        medical_notes: fields.medical_notes,
        class_id: input.class_id,
    };

    child_repository::update_child(conn, id, &updated)?
        .ok_or_else(|| AppError::NotFound(format!("child {id} not found")))
}

/// Sets a child's status to `ARCHIVED`. Never hard deletes. `AppError::NotFound`
/// if `id` does not exist.
pub(crate) fn archive_child(conn: &Connection, id: i64) -> Result<Child, AppError> {
    child_repository::archive_child(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("child {id} not found")))
}

/// Assigns `child_id` to `class_id` (Phase 10.3) — the dedicated,
/// single-purpose counterpart to setting `class_id` via the general
/// `update_child` path, used by the Child Profile's "Assigner une
/// classe" quick action. Validates, in order: the child exists, and
/// (unless the child is already in this exact class — an idempotent
/// re-assign, allowed trivially) the class has room. `AppError::NotFound`
/// if `child_id` does not exist; `AppError::Validation` if `class_id`
/// does not exist or is full.
pub(crate) fn assign_child_to_class(conn: &Connection, child_id: i64, class_id: i64) -> Result<Child, AppError> {
    let child = child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))?;

    if child.class_id != Some(class_id) {
        validate_class_has_room(conn, class_id)?;
    }

    child_repository::assign_child_to_class(conn, child_id, class_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

/// Clears `child_id`'s `class_id`. Always safe — no capacity validation
/// needed, freeing a spot can never make a class over-full. Idempotent:
/// calling this on an already-unassigned child still succeeds.
/// `AppError::NotFound` if `child_id` does not exist.
pub(crate) fn remove_child_from_class(conn: &Connection, child_id: i64) -> Result<Child, AppError> {
    child_repository::remove_child_from_class(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

/// Every child currently assigned to `class_id` — backs the Class
/// Detail page's "children in this class" roster. No existence check on
/// `class_id` — an unknown id simply yields an empty list, the same
/// convention `parent_document_service::get_parent_documents` already
/// uses for its own "list by foreign id" function.
pub(crate) fn list_children_by_class(conn: &Connection, class_id: i64) -> Result<Vec<Child>, AppError> {
    Ok(child_repository::list_children_by_class(conn, class_id)?)
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns one
/// page of children.
pub(crate) fn list_children(
    conn: &Connection,
    input: ListChildrenInput,
) -> Result<PagedResult<Child>, AppError> {
    let page = input.page.unwrap_or(DEFAULT_PAGE);
    if page < 1 {
        return Err(AppError::Validation("page must be at least 1".to_string()));
    }

    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
    if page_size < 1 {
        return Err(AppError::Validation(
            "page_size must be at least 1".to_string(),
        ));
    }
    if page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation(format!(
            "page_size must not exceed {MAX_PAGE_SIZE}"
        )));
    }

    let status = input
        .status
        .as_deref()
        .map(ChildStatus::parse)
        .transpose()
        .map_err(AppError::Validation)?;

    let sort_column = match &input.sort_by {
        Some(raw) => child_repository::resolve_sort_column(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort field: {raw}")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match &input.sort_direction {
        Some(raw) => child_repository::resolve_sort_direction(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort direction: {raw}")))?,
        None => DEFAULT_SORT_DIRECTION,
    };

    let filter = ChildListFilter {
        search: normalize_optional(&input.search),
        status,
        group_name: normalize_optional(&input.group_name),
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = child_repository::list_children(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Total number of children, regardless of status. Used by
/// `get_dashboard_stats` (Step 8.2.1).
pub(crate) fn count_all_children(conn: &Connection) -> Result<i64, AppError> {
    Ok(child_repository::count_all(conn)?)
}

/// Number of children currently `ACTIVE`. Used by `get_dashboard_stats`
/// (Step 8.2.1).
pub(crate) fn count_active_children(conn: &Connection) -> Result<i64, AppError> {
    Ok(child_repository::count_active(conn)?)
}

/// Number of children enrolled in the current calendar month. Used by
/// `get_dashboard_stats` (Step 8.2.1).
pub(crate) fn count_new_registrations_this_month(conn: &Connection) -> Result<i64, AppError> {
    Ok(child_repository::count_new_registrations_this_month(conn)?)
}

/// Number of classes/groups currently recorded in `classes`. Used by
/// `get_dashboard_stats`; reads `class_repository` directly, the same
/// cross-module repository-read pattern `class_service.rs` already uses
/// for `child_repository` (rule: services may read another module's
/// repository directly, never its raw SQL).
pub(crate) fn count_classes(conn: &Connection) -> Result<i64, AppError> {
    Ok(class_repository::count_classes(conn)?)
}

/// Aggregate counts for the Dashboard: total children, active children,
/// children enrolled this calendar month, and the real number of
/// classes/groups. Reuses the counting functions above rather than
/// querying a repository directly, so there is exactly one place each
/// count is computed.
pub(crate) fn get_dashboard_stats(conn: &Connection) -> Result<DashboardStats, AppError> {
    Ok(DashboardStats {
        total_children: count_all_children(conn)?,
        active_children: count_active_children(conn)?,
        new_registrations: count_new_registrations_this_month(conn)?,
        groups_count: count_classes(conn)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    /// Creates an active teacher and a class taught by them, returning
    /// the class id — mirrors `class_service.rs`'s own test helpers.
    fn create_test_class(conn: &Connection, capacity: i64) -> i64 {
        use crate::models::employee::{EmployeeStatus, EmployeeType};
        use crate::repositories::class_repository::NewClass;
        use crate::repositories::employee_repository::{self, NewEmployee};

        let teacher_id = employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Ben".to_string(),
                phone: "0550000000".to_string(),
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
                name: "TAHDIRI 1".to_string(),
                level: "TAHDIRI".to_string(),
                capacity,
                description: None,
                school_year: "2026-2027".to_string(),
            },
        )
        .unwrap()
        .id
    }

    fn valid_input() -> CreateChildInput {
        CreateChildInput {
            first_name: "Alice".to_string(),
            last_name: "Doe".to_string(),
            date_of_birth: "2020-05-10".to_string(),
            gender: "FEMALE".to_string(),
            place_of_birth: None,
            enrollment_date: "2026-01-15".to_string(),
            group_name: None,
            status: None,
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: None,
        }
    }

    #[test]
    fn creates_a_valid_child_with_default_active_status() {
        let mut conn = setup_db();

        let child = create_child(&mut conn, valid_input()).expect("should create child");

        assert_eq!(child.first_name, "Alice");
        assert_eq!(child.status, ChildStatus::Active);
        assert!(child.registration_number.starts_with("CRE-2026-"));
    }

    #[test]
    fn rejects_empty_first_name() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.first_name = "   ".to_string();

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_last_name() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.last_name = "".to_string();

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_future_birth_date() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.date_of_birth = "2999-01-01".to_string();

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_invalid_gender() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.gender = "OTHER".to_string();

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn creates_a_child_with_contact_and_medical_fields() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.primary_phone = Some("0550 00 00 00".to_string());
        input.allergies = Some("Arachides".to_string());
        input.medical_notes = Some("Asthme léger".to_string());

        let child = create_child(&mut conn, input).expect("should create child");

        assert_eq!(child.primary_phone.as_deref(), Some("0550 00 00 00"));
        assert_eq!(child.allergies.as_deref(), Some("Arachides"));
        assert_eq!(child.medical_notes.as_deref(), Some("Asthme léger"));
    }

    #[test]
    fn creates_a_child_without_contact_and_medical_fields() {
        let mut conn = setup_db();

        let child = create_child(&mut conn, valid_input()).expect("should create child");

        assert_eq!(child.primary_phone, None);
        assert_eq!(child.allergies, None);
        assert_eq!(child.medical_notes, None);
    }

    #[test]
    fn accepts_practical_international_phone_formats() {
        let mut conn = setup_db();
        for phone in ["0550 00 00 00", "+213 550 00 00 00", "043 00 00 00", "01-23-45-67-89"] {
            let mut input = valid_input();
            input.primary_phone = Some(phone.to_string());
            let result = create_child(&mut conn, input);
            assert!(result.is_ok(), "expected {phone} to be accepted");
        }
    }

    #[test]
    fn rejects_phone_with_invalid_characters() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.primary_phone = Some("call-me@0550".to_string());

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_over_max_length() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.primary_phone = Some("0".repeat(MAX_PHONE_LENGTH + 1));

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_allergies_over_max_length() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.allergies = Some("a".repeat(MAX_ALLERGIES_LENGTH + 1));

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_medical_notes_over_max_length() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.medical_notes = Some("a".repeat(MAX_MEDICAL_NOTES_LENGTH + 1));

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_nonexistent_child_fails() {
        let conn = setup_db();
        let result = get_child(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_works_and_preserves_created_at() {
        let mut conn = setup_db();
        let created = create_child(&mut conn, valid_input()).unwrap();

        let update_input = UpdateChildInput {
            first_name: "Alicia".to_string(),
            last_name: created.last_name.clone(),
            date_of_birth: created.date_of_birth.clone(),
            gender: created.gender.as_str().to_string(),
            place_of_birth: None,
            enrollment_date: created.enrollment_date.clone(),
            group_name: None,
            status: "ACTIVE".to_string(),
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: None,
        };

        let updated = update_child(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.first_name, "Alicia");
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_nonexistent_child_fails() {
        let conn = setup_db();
        let update_input = UpdateChildInput {
            first_name: "Alice".to_string(),
            last_name: "Doe".to_string(),
            date_of_birth: "2020-01-01".to_string(),
            gender: "FEMALE".to_string(),
            place_of_birth: None,
            enrollment_date: "2026-01-01".to_string(),
            group_name: None,
            status: "ACTIVE".to_string(),
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: None,
        };

        let result = update_child(&conn, 999, update_input);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn archive_changes_status_to_archived() {
        let mut conn = setup_db();
        let created = create_child(&mut conn, valid_input()).unwrap();

        let archived = archive_child(&conn, created.id).unwrap();

        assert_eq!(archived.status, ChildStatus::Archived);
    }

    #[test]
    fn list_children_applies_defaults_and_returns_paged_result() {
        let mut conn = setup_db();
        create_child(&mut conn, valid_input()).unwrap();

        let result = list_children(&conn, ListChildrenInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
    }

    #[test]
    fn list_children_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListChildrenInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_children(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_children_rejects_unknown_sort_field() {
        let conn = setup_db();
        let input = ListChildrenInput {
            sort_by: Some("id; DROP TABLE children".to_string()),
            ..Default::default()
        };

        let result = list_children(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_dashboard_stats_reflects_totals_active_status_and_this_month() {
        let mut conn = setup_db();

        let mut old_input = valid_input();
        old_input.enrollment_date = "2000-01-01".to_string();
        create_child(&mut conn, old_input).unwrap();

        let created = create_child(&mut conn, valid_input()).unwrap();
        archive_child(&conn, created.id).unwrap();

        let stats = get_dashboard_stats(&conn).unwrap();

        assert_eq!(stats.total_children, 2);
        // The old-enrollment child is untouched (still ACTIVE); only the
        // second one was archived above.
        assert_eq!(stats.active_children, 1);
        assert_eq!(stats.groups_count, 0);
        // `valid_input()` uses a fixed 2026-01-15 enrollment date, not
        // necessarily "this month" relative to whenever the test runs —
        // only the deliberately old registration must never be counted.
        assert!(stats.new_registrations <= 1);
    }

    #[test]
    fn get_dashboard_stats_groups_count_is_zero_with_no_classes() {
        let conn = setup_db();

        let stats = get_dashboard_stats(&conn).unwrap();

        assert_eq!(stats.groups_count, 0);
    }

    #[test]
    fn get_dashboard_stats_groups_count_reflects_three_existing_classes() {
        let conn = setup_db();
        create_test_class(&conn, 10);
        create_test_class(&conn, 10);
        create_test_class(&conn, 10);

        let stats = get_dashboard_stats(&conn).unwrap();

        assert_eq!(stats.groups_count, 3);
    }

    #[test]
    fn get_dashboard_stats_groups_count_increases_when_a_class_is_added() {
        let conn = setup_db();
        create_test_class(&conn, 10);
        assert_eq!(get_dashboard_stats(&conn).unwrap().groups_count, 1);

        create_test_class(&conn, 10);

        assert_eq!(get_dashboard_stats(&conn).unwrap().groups_count, 2);
    }

    #[test]
    fn get_dashboard_stats_groups_count_decreases_when_a_class_is_removed() {
        let conn = setup_db();
        let first_class_id = create_test_class(&conn, 10);
        create_test_class(&conn, 10);
        assert_eq!(get_dashboard_stats(&conn).unwrap().groups_count, 2);

        class_repository::delete_class(&conn, first_class_id).unwrap();

        assert_eq!(get_dashboard_stats(&conn).unwrap().groups_count, 1);
    }

    #[test]
    fn create_child_with_a_class_that_has_room_succeeds() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 20);
        let mut input = valid_input();
        input.class_id = Some(class_id);

        let child = create_child(&mut conn, input).expect("should create child");

        assert_eq!(child.class_id, Some(class_id));
    }

    #[test]
    fn create_child_rejects_assignment_to_a_full_class() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 1);
        let mut first_input = valid_input();
        first_input.class_id = Some(class_id);
        create_child(&mut conn, first_input).unwrap();

        let mut second_input = valid_input();
        second_input.class_id = Some(class_id);
        let result = create_child(&mut conn, second_input);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_child_rejects_assignment_to_a_nonexistent_class() {
        let mut conn = setup_db();
        let mut input = valid_input();
        input.class_id = Some(999);

        let result = create_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_child_editing_an_unrelated_field_in_a_full_class_still_succeeds() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 1);
        let mut input = valid_input();
        input.class_id = Some(class_id);
        let created = create_child(&mut conn, input).unwrap();

        let mut update_input = UpdateChildInput {
            first_name: "Alicia".to_string(),
            last_name: created.last_name.clone(),
            date_of_birth: created.date_of_birth.clone(),
            gender: created.gender.as_str().to_string(),
            place_of_birth: None,
            enrollment_date: created.enrollment_date.clone(),
            group_name: None,
            status: "ACTIVE".to_string(),
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: Some(class_id),
        };
        update_input.first_name = "Alicia".to_string();

        let updated = update_child(&conn, created.id, update_input).expect("update should succeed");

        assert_eq!(updated.first_name, "Alicia");
        assert_eq!(updated.class_id, Some(class_id));
    }

    #[test]
    fn update_child_rejects_moving_to_a_full_class() {
        let mut conn = setup_db();
        let full_class_id = create_test_class(&conn, 1);
        create_child(&mut conn, {
            let mut input = valid_input();
            input.class_id = Some(full_class_id);
            input
        })
        .unwrap();
        let created = create_child(&mut conn, valid_input()).unwrap();

        let update_input = UpdateChildInput {
            first_name: created.first_name.clone(),
            last_name: created.last_name.clone(),
            date_of_birth: created.date_of_birth.clone(),
            gender: created.gender.as_str().to_string(),
            place_of_birth: None,
            enrollment_date: created.enrollment_date.clone(),
            group_name: None,
            status: "ACTIVE".to_string(),
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: Some(full_class_id),
        };

        let result = update_child(&conn, created.id, update_input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_child_clearing_class_id_never_checks_capacity() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 1);
        let mut input = valid_input();
        input.class_id = Some(class_id);
        let created = create_child(&mut conn, input).unwrap();

        let update_input = UpdateChildInput {
            first_name: created.first_name.clone(),
            last_name: created.last_name.clone(),
            date_of_birth: created.date_of_birth.clone(),
            gender: created.gender.as_str().to_string(),
            place_of_birth: None,
            enrollment_date: created.enrollment_date.clone(),
            group_name: None,
            status: "ACTIVE".to_string(),
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: None,
        };

        let updated = update_child(&conn, created.id, update_input).expect("clearing class should succeed");

        assert_eq!(updated.class_id, None);
    }

    #[test]
    fn assign_child_to_class_succeeds_when_room_available() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 20);
        let created = create_child(&mut conn, valid_input()).unwrap();

        let assigned = assign_child_to_class(&conn, created.id, class_id).expect("should assign");

        assert_eq!(assigned.class_id, Some(class_id));
    }

    #[test]
    fn assign_child_to_class_rejects_a_full_class() {
        let mut conn = setup_db();
        let full_class_id = create_test_class(&conn, 1);
        create_child(&mut conn, {
            let mut input = valid_input();
            input.class_id = Some(full_class_id);
            input
        })
        .unwrap();
        let created = create_child(&mut conn, valid_input()).unwrap();

        let result = assign_child_to_class(&conn, created.id, full_class_id);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn assign_child_to_class_rejects_unknown_child() {
        let conn = setup_db();
        let class_id = create_test_class(&conn, 20);

        let result = assign_child_to_class(&conn, 999, class_id);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn assign_child_to_class_rejects_unknown_class() {
        let mut conn = setup_db();
        let created = create_child(&mut conn, valid_input()).unwrap();

        let result = assign_child_to_class(&conn, created.id, 999);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn remove_child_from_class_clears_assignment() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 20);
        let mut input = valid_input();
        input.class_id = Some(class_id);
        let created = create_child(&mut conn, input).unwrap();

        let updated = remove_child_from_class(&conn, created.id).expect("should remove");

        assert_eq!(updated.class_id, None);
    }

    #[test]
    fn remove_child_from_class_rejects_unknown_child() {
        let conn = setup_db();
        let result = remove_child_from_class(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_children_by_class_returns_only_assigned_children() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn, 20);
        let mut input = valid_input();
        input.class_id = Some(class_id);
        let assigned = create_child(&mut conn, input).unwrap();
        create_child(&mut conn, valid_input()).unwrap();

        let children = list_children_by_class(&conn, class_id).unwrap();

        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id, assigned.id);
    }
}
