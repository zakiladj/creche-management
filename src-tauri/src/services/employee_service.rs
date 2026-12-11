//! Service layer for the Employees module (Phase 10.1, extended in
//! Phase 10.1.1 with the profile/HR fields from migration 0006),
//! mirroring `parent_service.rs`'s exact shape: same
//! validation/error-handling style, same `ListXInput`/paging/sort
//! -whitelist conventions. `status` defaulting on create mirrors
//! `child_service::create_child`'s own `status` handling exactly
//! (resolved outside the shared validation helper, required on update).
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::employee::{Employee, EmployeeStatus, EmployeeType};
use crate::models::PagedResult;
use crate::repositories::child_repository::resolve_sort_direction;
use crate::repositories::employee_repository::{self, EmployeeListFilter, NewEmployee, UpdatedEmployee};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "last_name";
const DEFAULT_SORT_DIRECTION: &str = "ASC";

const MAX_PHONE_LENGTH: usize = 30;
const MAX_EMAIL_LENGTH: usize = 254;
const MAX_ADDRESS_LENGTH: usize = 500;
const MAX_LEVEL_LENGTH: usize = 100;
const MAX_BARCODE_LENGTH: usize = 100;

/// Raw input for `create_employee`. `status` defaults to `ACTIVE` when
/// not supplied — same convention as `CreateChildInput.status`.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateEmployeeInput {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub employee_type: String,
    pub status: Option<String>,
    pub barcode_code: Option<String>,
    pub salary: Option<f64>,
    pub level: Option<String>,
    pub hire_date: Option<String>,
}

/// Raw input for `update_employee`. `status` is required here (unlike
/// `CreateEmployeeInput`) — same asymmetry `UpdateChildInput.status`
/// already has relative to `CreateChildInput.status`: an existing
/// employee's status is never ambiguous, so there is nothing to default.
#[derive(Debug, Deserialize)]
pub(crate) struct UpdateEmployeeInput {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub employee_type: String,
    pub status: String,
    pub barcode_code: Option<String>,
    pub salary: Option<f64>,
    pub level: Option<String>,
    pub hire_date: Option<String>,
}

/// Raw input for `list_employees`. Every field is optional; defaults and
/// limits are applied by this service. `employee_type`/`status` let a
/// caller — most importantly a future Class/Groups module — filter down
/// to, e.g., only active `TEACHER` rows in one call.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListEmployeesInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub employee_type: Option<String>,
    pub status: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

// --- Validation helpers ---
//
// Deliberate, documented duplicates of the same-named private functions
// in `child_service.rs`/`parent_service.rs` (private there, and both
// files are off-limits to modify this step) — identical logic, applying
// this project's *existing* validation patterns to the Employee entity
// rather than inventing new ones (e.g. no email-format regex, same
// reasoning as `parent_service.rs`'s own note on this). `parse_iso_date`/
// `is_leap_year` are duplicated from `child_service.rs` for `hire_date`
// — format only, no "not in the future" check (unlike
// `date_of_birth`/`is_in_the_future`): a hire date can legitimately be
// set in advance of a new employee's actual start.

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

/// Validates a free-text optional field's length only — same pattern
/// `parent_service::validate_max_length` uses for `email`/`address`.
fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Basic, deliberately permissive phone validation — identical rules to
/// `parent_service::validate_phone` (a reasonable length and a safe
/// character set: digits, spaces, `+`, `-`, parentheses).
fn validate_phone(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();

    if trimmed.chars().count() > MAX_PHONE_LENGTH {
        return Err(AppError::Validation(format!(
            "phone must not exceed {MAX_PHONE_LENGTH} characters"
        )));
    }

    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let only_allowed_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')'));

    if !has_digit || !only_allowed_chars {
        return Err(AppError::Validation("phone contains invalid characters".to_string()));
    }

    Ok(trimmed.to_string())
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Duplicated from `child_service::parse_iso_date` (private there) —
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

/// Parses a raw `employee_type` string into an `EmployeeType`, turning
/// `EmployeeType::parse`'s plain `String` error into the project's
/// `AppError::Validation` — same translation `child_service.rs` already
/// applies to `Gender::parse`/`ChildStatus::parse`.
fn parse_employee_type(value: &str) -> Result<EmployeeType, AppError> {
    EmployeeType::parse(value.trim()).map_err(AppError::Validation)
}

/// Same translation as `parse_employee_type`, for `EmployeeStatus`.
fn parse_employee_status(value: &str) -> Result<EmployeeStatus, AppError> {
    EmployeeStatus::parse(value.trim()).map_err(AppError::Validation)
}

/// A salary, when supplied, must be a finite, non-negative amount — the
/// only sanity check that has an obvious, universal answer without
/// inventing a currency/precision policy this project has no precedent
/// for.
fn validate_salary(value: f64) -> Result<f64, AppError> {
    if !value.is_finite() || value < 0.0 {
        return Err(AppError::Validation("salary must be a non-negative number".to_string()));
    }
    Ok(value)
}

struct ValidatedEmployeeFields {
    first_name: String,
    last_name: String,
    phone: String,
    secondary_phone: Option<String>,
    email: Option<String>,
    address: Option<String>,
    employee_type: EmployeeType,
    barcode_code: Option<String>,
    salary: Option<f64>,
    level: Option<String>,
    hire_date: Option<String>,
}

/// Runs the domain validation shared by create and update: required
/// fields (`first_name`, `last_name`, `phone`, `employee_type`), phone
/// character set/length for `phone`/`secondary_phone`, length caps on
/// the free-text optional fields, a valid `employee_type`, a
/// non-negative `salary`, and a well-formed `hire_date`. `status` is
/// deliberately **not** validated here — see the note on
/// `CreateEmployeeInput`/`UpdateEmployeeInput` above for why its
/// handling differs between create and update.
#[allow(clippy::too_many_arguments)]
fn validate_employee_fields(
    first_name: &str,
    last_name: &str,
    phone: &str,
    secondary_phone: &Option<String>,
    email: &Option<String>,
    address: &Option<String>,
    employee_type: &str,
    barcode_code: &Option<String>,
    salary: Option<f64>,
    level: &Option<String>,
    hire_date: &Option<String>,
) -> Result<ValidatedEmployeeFields, AppError> {
    let first_name = require_non_empty("first_name", first_name)?;
    let last_name = require_non_empty("last_name", last_name)?;
    let phone = validate_phone(&require_non_empty("phone", phone)?)?;

    let secondary_phone = match normalize_optional(secondary_phone) {
        Some(raw) => Some(validate_phone(&raw)?),
        None => None,
    };
    let email = match normalize_optional(email) {
        Some(raw) => Some(validate_max_length("email", &raw, MAX_EMAIL_LENGTH)?),
        None => None,
    };
    let address = match normalize_optional(address) {
        Some(raw) => Some(validate_max_length("address", &raw, MAX_ADDRESS_LENGTH)?),
        None => None,
    };
    let employee_type = parse_employee_type(&require_non_empty("employee_type", employee_type)?)?;
    let barcode_code = match normalize_optional(barcode_code) {
        Some(raw) => Some(validate_max_length("barcode_code", &raw, MAX_BARCODE_LENGTH)?),
        None => None,
    };
    let salary = match salary {
        Some(raw) => Some(validate_salary(raw)?),
        None => None,
    };
    let level = match normalize_optional(level) {
        Some(raw) => Some(validate_max_length("level", &raw, MAX_LEVEL_LENGTH)?),
        None => None,
    };
    let hire_date = match normalize_optional(hire_date) {
        Some(raw) => Some(parse_iso_date("hire_date", &raw)?),
        None => None,
    };

    Ok(ValidatedEmployeeFields {
        first_name,
        last_name,
        phone,
        secondary_phone,
        email,
        address,
        employee_type,
        barcode_code,
        salary,
        level,
        hire_date,
    })
}

/// Validates `input` and inserts the new employee. `status` defaults to
/// `ACTIVE` when not supplied — mirrors `child_service::create_child`.
pub(crate) fn create_employee(conn: &Connection, input: CreateEmployeeInput) -> Result<Employee, AppError> {
    let status = match &input.status {
        Some(raw) => parse_employee_status(raw)?,
        None => EmployeeStatus::Active,
    };

    let fields = validate_employee_fields(
        &input.first_name,
        &input.last_name,
        &input.phone,
        &input.secondary_phone,
        &input.email,
        &input.address,
        &input.employee_type,
        &input.barcode_code,
        input.salary,
        &input.level,
        &input.hire_date,
    )?;

    let new_employee = NewEmployee {
        first_name: fields.first_name,
        last_name: fields.last_name,
        phone: fields.phone,
        secondary_phone: fields.secondary_phone,
        email: fields.email,
        address: fields.address,
        employee_type: fields.employee_type,
        status,
        barcode_code: fields.barcode_code,
        salary: fields.salary,
        level: fields.level,
        hire_date: fields.hire_date,
    };

    Ok(employee_repository::create_employee(conn, &new_employee)?)
}

/// Fetches an employee by id, returning `AppError::NotFound` if it does
/// not exist.
pub(crate) fn get_employee_by_id(conn: &Connection, id: i64) -> Result<Employee, AppError> {
    employee_repository::get_employee_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {id} not found")))
}

/// Validates `input` with the same rules as creation and overwrites the
/// employee's editable fields. Never creates a new row: an unknown `id`
/// yields `AppError::NotFound`. File-backed fields (`photo_path`,
/// documents) are untouched — see `employee_photo_service`/
/// `employee_document_service`.
pub(crate) fn update_employee(
    conn: &Connection,
    id: i64,
    input: UpdateEmployeeInput,
) -> Result<Employee, AppError> {
    let status = parse_employee_status(&input.status)?;

    let fields = validate_employee_fields(
        &input.first_name,
        &input.last_name,
        &input.phone,
        &input.secondary_phone,
        &input.email,
        &input.address,
        &input.employee_type,
        &input.barcode_code,
        input.salary,
        &input.level,
        &input.hire_date,
    )?;

    let updated = UpdatedEmployee {
        first_name: fields.first_name,
        last_name: fields.last_name,
        phone: fields.phone,
        secondary_phone: fields.secondary_phone,
        email: fields.email,
        address: fields.address,
        employee_type: fields.employee_type,
        status,
        barcode_code: fields.barcode_code,
        salary: fields.salary,
        level: fields.level,
        hire_date: fields.hire_date,
    };

    employee_repository::update_employee(conn, id, &updated)?
        .ok_or_else(|| AppError::NotFound(format!("employee {id} not found")))
}

/// Deletes an employee — a genuine hard delete, unchanged since Phase
/// 10.1. Still exists and still works exactly as before, but is no
/// longer the intended way to "remove" an employee from daily use:
/// `update_employee` with `status: "INACTIVE"` is (see
/// `models::employee::EmployeeStatus`'s own doc comment). No other
/// table references `employees.id` in this phase, so this delete still
/// has no cascade implications to reason about.
pub(crate) fn delete_employee(conn: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = employee_repository::delete_employee(conn, id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("employee {id} not found")));
    }
    Ok(())
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of employees. `employee_type`/`status` are parsed the same
/// way as the equivalent create/update fields, and AND-combined in the
/// repository filter — together they implement the explicit "all active
/// teachers" future requirement.
pub(crate) fn list_employees(conn: &Connection, input: ListEmployeesInput) -> Result<PagedResult<Employee>, AppError> {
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

    let sort_column = match &input.sort_by {
        Some(raw) => employee_repository::resolve_sort_column(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort field: {raw}")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match &input.sort_direction {
        // Reuses `child_repository::resolve_sort_direction` rather than
        // duplicating it — same reasoning `parent_service.rs` already
        // documented for doing this (it is `pub(crate)` and
        // entity-agnostic).
        Some(raw) => resolve_sort_direction(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort direction: {raw}")))?,
        None => DEFAULT_SORT_DIRECTION,
    };

    let employee_type = match &input.employee_type {
        Some(raw) => Some(parse_employee_type(raw)?),
        None => None,
    };

    let status = match &input.status {
        Some(raw) => Some(parse_employee_status(raw)?),
        None => None,
    };

    let filter = EmployeeListFilter {
        search: normalize_optional(&input.search),
        employee_type,
        status,
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = employee_repository::list_employees(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn valid_input() -> CreateEmployeeInput {
        CreateEmployeeInput {
            first_name: "Sara".to_string(),
            last_name: "Ben".to_string(),
            phone: "0550000000".to_string(),
            secondary_phone: None,
            email: None,
            address: None,
            employee_type: "TEACHER".to_string(),
            status: None,
            barcode_code: None,
            salary: None,
            level: None,
            hire_date: None,
        }
    }

    fn valid_update_input(employee: &Employee) -> UpdateEmployeeInput {
        UpdateEmployeeInput {
            first_name: employee.first_name.clone(),
            last_name: employee.last_name.clone(),
            phone: employee.phone.clone(),
            secondary_phone: None,
            email: None,
            address: None,
            employee_type: "TEACHER".to_string(),
            status: "ACTIVE".to_string(),
            barcode_code: None,
            salary: None,
            level: None,
            hire_date: None,
        }
    }

    #[test]
    fn creates_a_valid_employee() {
        let conn = setup_db();

        let employee = create_employee(&conn, valid_input()).expect("should create employee");

        assert_eq!(employee.first_name, "Sara");
        assert_eq!(employee.last_name, "Ben");
        assert_eq!(employee.phone, "0550000000");
        assert_eq!(employee.employee_type, EmployeeType::Teacher);
    }

    #[test]
    fn defaults_status_to_active_when_not_supplied() {
        let conn = setup_db();

        let employee = create_employee(&conn, valid_input()).unwrap();

        assert_eq!(employee.status, EmployeeStatus::Active);
    }

    #[test]
    fn create_accepts_an_explicit_inactive_status() {
        let conn = setup_db();
        let mut input = valid_input();
        input.status = Some("INACTIVE".to_string());

        let employee = create_employee(&conn, input).unwrap();

        assert_eq!(employee.status, EmployeeStatus::Inactive);
    }

    #[test]
    fn rejects_empty_first_name() {
        let conn = setup_db();
        let mut input = valid_input();
        input.first_name = "   ".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_last_name() {
        let conn = setup_db();
        let mut input = valid_input();
        input.last_name = "".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_phone() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "   ".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_with_invalid_characters() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "call-me@0550".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "0".repeat(MAX_PHONE_LENGTH + 1);

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_invalid_secondary_phone() {
        let conn = setup_db();
        let mut input = valid_input();
        input.secondary_phone = Some("not-a-phone!".to_string());

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_email_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.email = Some(format!("{}@example.com", "a".repeat(MAX_EMAIL_LENGTH)));

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_employee_type() {
        let conn = setup_db();
        let mut input = valid_input();
        input.employee_type = "   ".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_employee_type() {
        let conn = setup_db();
        let mut input = valid_input();
        input.employee_type = "NURSE".to_string();

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_status() {
        let conn = setup_db();
        let mut input = valid_input();
        input.status = Some("ON_LEAVE".to_string());

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_negative_salary() {
        let conn = setup_db();
        let mut input = valid_input();
        input.salary = Some(-100.0);

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_a_zero_salary() {
        let conn = setup_db();
        let mut input = valid_input();
        input.salary = Some(0.0);

        let result = create_employee(&conn, input);
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_a_malformed_hire_date() {
        let conn = setup_db();
        let mut input = valid_input();
        input.hire_date = Some("2024/09/01".to_string());

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_barcode_code_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.barcode_code = Some("a".repeat(MAX_BARCODE_LENGTH + 1));

        let result = create_employee(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_duplicate_barcode_code() {
        let conn = setup_db();
        let mut first = valid_input();
        first.barcode_code = Some("BADGE-001".to_string());
        create_employee(&conn, first).unwrap();

        let mut second = valid_input();
        second.phone = "0551111111".to_string();
        second.barcode_code = Some("BADGE-001".to_string());

        let result = create_employee(&conn, second);
        assert!(matches!(result, Err(AppError::Database(_))));
    }

    #[test]
    fn accepts_every_documented_employee_type() {
        let conn = setup_db();

        for (index, employee_type) in ["TEACHER", "RECEPTION", "AIDE", "CLEANING", "DIRECTOR", "OTHER"]
            .iter()
            .enumerate()
        {
            let mut input = valid_input();
            input.employee_type = employee_type.to_string();
            input.phone = format!("055000000{index}");

            let result = create_employee(&conn, input);
            assert!(result.is_ok(), "employee_type '{employee_type}' should be accepted");
        }
    }

    #[test]
    fn creates_an_employee_with_all_optional_fields() {
        let conn = setup_db();
        let mut input = valid_input();
        input.email = Some("sara.ben@example.com".to_string());
        input.address = Some("12 Rue Example".to_string());
        input.secondary_phone = Some("0660000000".to_string());
        input.barcode_code = Some("BADGE-010".to_string());
        input.salary = Some(45000.0);
        input.level = Some("Senior".to_string());
        input.hire_date = Some("2024-09-01".to_string());

        let employee = create_employee(&conn, input).expect("should create employee");

        assert_eq!(employee.email.as_deref(), Some("sara.ben@example.com"));
        assert_eq!(employee.address.as_deref(), Some("12 Rue Example"));
        assert_eq!(employee.secondary_phone.as_deref(), Some("0660000000"));
        assert_eq!(employee.barcode_code.as_deref(), Some("BADGE-010"));
        assert_eq!(employee.salary, Some(45000.0));
        assert_eq!(employee.level.as_deref(), Some("Senior"));
        assert_eq!(employee.hire_date.as_deref(), Some("2024-09-01"));
    }

    #[test]
    fn get_nonexistent_employee_fails() {
        let conn = setup_db();
        let result = get_employee_by_id(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_works_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_employee(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input(&created);
        update_input.first_name = "Sarah".to_string();
        update_input.employee_type = "DIRECTOR".to_string();

        let updated = update_employee(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.first_name, "Sarah");
        assert_eq!(updated.employee_type, EmployeeType::Director);
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_can_transition_status_to_inactive_without_deleting_the_row() {
        let conn = setup_db();
        let created = create_employee(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input(&created);
        update_input.status = "INACTIVE".to_string();

        let updated = update_employee(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.status, EmployeeStatus::Inactive);
        // The row is still fetchable by id — deactivating is not deleting.
        assert!(get_employee_by_id(&conn, created.id).is_ok());
    }

    #[test]
    fn update_nonexistent_employee_fails() {
        let conn = setup_db();
        let update_input = UpdateEmployeeInput {
            first_name: "Sara".to_string(),
            last_name: "Ben".to_string(),
            phone: "0550000000".to_string(),
            secondary_phone: None,
            email: None,
            address: None,
            employee_type: "TEACHER".to_string(),
            status: "ACTIVE".to_string(),
            barcode_code: None,
            salary: None,
            level: None,
            hire_date: None,
        };

        let result = update_employee(&conn, 999, update_input);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_rejects_an_unknown_employee_type() {
        let conn = setup_db();
        let created = create_employee(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input(&created);
        update_input.employee_type = "NURSE".to_string();

        let result = update_employee(&conn, created.id, update_input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_rejects_an_unknown_status() {
        let conn = setup_db();
        let created = create_employee(&conn, valid_input()).unwrap();

        let mut update_input = valid_update_input(&created);
        update_input.status = "ON_LEAVE".to_string();

        let result = update_employee(&conn, created.id, update_input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn delete_removes_the_employee() {
        let conn = setup_db();
        let created = create_employee(&conn, valid_input()).unwrap();

        delete_employee(&conn, created.id).unwrap();

        assert!(matches!(get_employee_by_id(&conn, created.id), Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_nonexistent_employee_fails() {
        let conn = setup_db();
        let result = delete_employee(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_employees_applies_defaults_and_returns_paged_result() {
        let conn = setup_db();
        create_employee(&conn, valid_input()).unwrap();

        let result = list_employees(&conn, ListEmployeesInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
    }

    #[test]
    fn list_employees_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListEmployeesInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_employees(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_employees_rejects_unknown_sort_field() {
        let conn = setup_db();
        let input = ListEmployeesInput {
            sort_by: Some("id; DROP TABLE employees".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_employees_rejects_unknown_sort_direction() {
        let conn = setup_db();
        let input = ListEmployeesInput {
            sort_direction: Some("sideways".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_employees_rejects_an_unknown_employee_type_filter() {
        let conn = setup_db();
        let input = ListEmployeesInput {
            employee_type: Some("NURSE".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_employees_rejects_an_unknown_status_filter() {
        let conn = setup_db();
        let input = ListEmployeesInput {
            status: Some("ON_LEAVE".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_employees_filters_by_employee_type() {
        let conn = setup_db();
        create_employee(&conn, valid_input()).unwrap();
        let mut cleaner = valid_input();
        cleaner.employee_type = "CLEANING".to_string();
        cleaner.phone = "0551111111".to_string();
        create_employee(&conn, cleaner).unwrap();

        let input = ListEmployeesInput {
            employee_type: Some("TEACHER".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].employee_type, EmployeeType::Teacher);
    }

    #[test]
    fn list_employees_filters_active_teachers_together() {
        // The explicit future requirement this phase built for.
        let conn = setup_db();
        create_employee(&conn, valid_input()).unwrap(); // active teacher

        let mut inactive_teacher = valid_input();
        inactive_teacher.status = Some("INACTIVE".to_string());
        inactive_teacher.phone = "0551111111".to_string();
        create_employee(&conn, inactive_teacher).unwrap();

        let mut active_cleaner = valid_input();
        active_cleaner.employee_type = "CLEANING".to_string();
        active_cleaner.phone = "0552222222".to_string();
        create_employee(&conn, active_cleaner).unwrap();

        let input = ListEmployeesInput {
            employee_type: Some("TEACHER".to_string()),
            status: Some("ACTIVE".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].employee_type, EmployeeType::Teacher);
        assert_eq!(result.items[0].status, EmployeeStatus::Active);
    }

    #[test]
    fn list_employees_search_matches_name() {
        let conn = setup_db();
        create_employee(&conn, valid_input()).unwrap();
        let mut other = valid_input();
        other.first_name = "Ali".to_string();
        other.last_name = "Kadi".to_string();
        other.phone = "0551111111".to_string();
        create_employee(&conn, other).unwrap();

        let input = ListEmployeesInput {
            search: Some("Ali Kadi".to_string()),
            ..Default::default()
        };

        let result = list_employees(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].first_name, "Ali");
    }
}
