//! Service layer for the Classes/Groups module (Phase 10.2), mirroring
//! `employee_service.rs`'s exact shape: same validation/error-handling
//! style, same `ListXInput`/paging/sort-whitelist conventions. Owns the
//! one business rule a plain foreign key can't express — "the
//! responsible teacher must be an active teacher" — by reading
//! `employee_repository` directly (consuming the Employees module's
//! already-`pub(crate)` API, not modifying it — same cross-entity
//! read pattern `employee_service.rs` itself already uses for
//! `child_repository::resolve_sort_direction`). Also owns the
//! capacity/available-places computation (never stored — see
//! `count_children_in_class` below).
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::class::{Class, ClassWithStats};
use crate::models::employee::{EmployeeStatus, EmployeeType};
use crate::models::PagedResult;
use crate::repositories::child_repository::{self, resolve_sort_direction};
use crate::repositories::class_repository::{self, ClassListFilter, NewClass, UpdatedClass};
use crate::repositories::employee_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "name";
const DEFAULT_SORT_DIRECTION: &str = "ASC";

const MAX_NAME_LENGTH: usize = 100;
const MAX_LEVEL_LENGTH: usize = 100;
const MAX_DESCRIPTION_LENGTH: usize = 1000;
const MAX_SCHOOL_YEAR_LENGTH: usize = 20;
const MIN_CAPACITY: i64 = 1;
const MAX_CAPACITY: i64 = 200;

/// Raw input for `create_class`.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateClassInput {
    pub teacher_id: i64,
    pub name: String,
    pub level: String,
    pub capacity: i64,
    pub description: Option<String>,
    pub school_year: String,
}

/// Raw input for `update_class`. Mirrors `CreateClassInput` exactly —
/// like `employees`, `classes` has no backend-generated immutable field
/// to omit here.
#[derive(Debug, Deserialize)]
pub(crate) struct UpdateClassInput {
    pub teacher_id: i64,
    pub name: String,
    pub level: String,
    pub capacity: i64,
    pub description: Option<String>,
    pub school_year: String,
}

/// Raw input for `list_classes`. Every field is optional; defaults and
/// limits are applied by this service.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListClassesInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

// --- Validation helpers ---
//
// Deliberate, documented duplicates of the same-named private functions
// in `employee_service.rs`/`parent_service.rs` (private there, and both
// files are off-limits to modify this step) — identical logic.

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

fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_capacity(capacity: i64) -> Result<i64, AppError> {
    if capacity < MIN_CAPACITY {
        return Err(AppError::Validation(format!(
            "capacity must be at least {MIN_CAPACITY}"
        )));
    }
    if capacity > MAX_CAPACITY {
        return Err(AppError::Validation(format!(
            "capacity must not exceed {MAX_CAPACITY}"
        )));
    }
    Ok(capacity)
}

/// The core business rule this phase introduced: "only employees where
/// `employee_type = TEACHER` AND `status = ACTIVE` can be assigned as
/// responsible teacher." A plain foreign key can only check that
/// `teacher_id` references *some* existing employee — this condition on
/// *which* employee is enforced here instead, the same way this
/// project already layers business rules a database constraint alone
/// can't express.
fn validate_teacher(conn: &Connection, teacher_id: i64) -> Result<(), AppError> {
    let employee = employee_repository::get_employee_by_id(conn, teacher_id)?
        .ok_or_else(|| AppError::Validation("responsible teacher not found".to_string()))?;

    if employee.employee_type != EmployeeType::Teacher {
        return Err(AppError::Validation(
            "responsible teacher must have employee_type TEACHER".to_string(),
        ));
    }

    if employee.status != EmployeeStatus::Active {
        return Err(AppError::Validation(
            "responsible teacher must be ACTIVE".to_string(),
        ));
    }

    Ok(())
}

struct ValidatedClassFields {
    name: String,
    level: String,
    capacity: i64,
    description: Option<String>,
    school_year: String,
}

/// Runs the domain validation shared by create and update: required
/// fields (`name`, `level`, `school_year`), length caps, and a capacity
/// within `[MIN_CAPACITY, MAX_CAPACITY]`. `teacher_id` is validated
/// separately by `validate_teacher` (needs `conn`, unlike the other
/// fields here).
fn validate_class_fields(
    name: &str,
    level: &str,
    capacity: i64,
    description: &Option<String>,
    school_year: &str,
) -> Result<ValidatedClassFields, AppError> {
    let name = validate_max_length("name", &require_non_empty("name", name)?, MAX_NAME_LENGTH)?;
    let level = validate_max_length("level", &require_non_empty("level", level)?, MAX_LEVEL_LENGTH)?;
    let capacity = validate_capacity(capacity)?;
    let description = match normalize_optional(description) {
        Some(raw) => Some(validate_max_length("description", &raw, MAX_DESCRIPTION_LENGTH)?),
        None => None,
    };
    let school_year = validate_max_length(
        "school_year",
        &require_non_empty("school_year", school_year)?,
        MAX_SCHOOL_YEAR_LENGTH,
    )?;

    Ok(ValidatedClassFields {
        name,
        level,
        capacity,
        description,
        school_year,
    })
}

/// Computes how many children are currently assigned to a class, via
/// `child_repository::count_children_in_class` (Phase 10.3 — the real
/// query this function's own former stub predicted: "once such a
/// column/table exists"). `available_places` and every caller already
/// treated this function as the single source of truth for the count,
/// so nothing else needed to change when that day came.
fn count_children_in_class(conn: &Connection, class_id: i64) -> Result<i64, AppError> {
    Ok(child_repository::count_children_in_class(conn, class_id)?)
}

/// Wraps a `Class` with its computed statistics. `available_places` is
/// clamped at `0` so it can never go negative even if `capacity` were
/// ever lowered below an already-assigned count in the future.
fn to_class_with_stats(conn: &Connection, class: Class) -> Result<ClassWithStats, AppError> {
    let children_count = count_children_in_class(conn, class.id)?;
    let available_places = (class.capacity - children_count).max(0);
    Ok(ClassWithStats {
        class,
        children_count,
        available_places,
    })
}

/// Validates `input` (including the responsible-teacher business rule)
/// and inserts the new class.
pub(crate) fn create_class(conn: &Connection, input: CreateClassInput) -> Result<ClassWithStats, AppError> {
    validate_teacher(conn, input.teacher_id)?;

    let fields = validate_class_fields(
        &input.name,
        &input.level,
        input.capacity,
        &input.description,
        &input.school_year,
    )?;

    let new_class = NewClass {
        teacher_id: input.teacher_id,
        name: fields.name,
        level: fields.level,
        capacity: fields.capacity,
        description: fields.description,
        school_year: fields.school_year,
    };

    let class = class_repository::create_class(conn, &new_class)?;
    to_class_with_stats(conn, class)
}

/// Fetches a class by id, returning `AppError::NotFound` if it does not exist.
pub(crate) fn get_class_by_id(conn: &Connection, id: i64) -> Result<ClassWithStats, AppError> {
    let class = class_repository::get_class_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("class {id} not found")))?;
    to_class_with_stats(conn, class)
}

/// Validates `input` (including the responsible-teacher business rule,
/// re-checked on every update — a teacher who has since become
/// `INACTIVE` can no longer be *kept* as responsible teacher either)
/// and overwrites the class's editable fields. Never creates a new row:
/// an unknown `id` yields `AppError::NotFound`.
pub(crate) fn update_class(conn: &Connection, id: i64, input: UpdateClassInput) -> Result<ClassWithStats, AppError> {
    validate_teacher(conn, input.teacher_id)?;

    let fields = validate_class_fields(
        &input.name,
        &input.level,
        input.capacity,
        &input.description,
        &input.school_year,
    )?;

    let updated = UpdatedClass {
        teacher_id: input.teacher_id,
        name: fields.name,
        level: fields.level,
        capacity: fields.capacity,
        description: fields.description,
        school_year: fields.school_year,
    };

    let class = class_repository::update_class(conn, id, &updated)?
        .ok_or_else(|| AppError::NotFound(format!("class {id} not found")))?;
    to_class_with_stats(conn, class)
}

/// Deletes a class. `classes` has no status/lifecycle column (same
/// deliberate schema decision already made for `parents`/`employees`),
/// and no other table references `classes.id` in this phase, so this is
/// a plain hard delete with no related data at risk. This is a thin
/// translation of `class_repository::delete_class`'s existing `bool`
/// (found/not-found) result into this project's usual
/// `AppError::NotFound` convention.
pub(crate) fn delete_class(conn: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = class_repository::delete_class(conn, id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("class {id} not found")));
    }
    Ok(())
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of classes, each wrapped with its computed statistics.
pub(crate) fn list_classes(conn: &Connection, input: ListClassesInput) -> Result<PagedResult<ClassWithStats>, AppError> {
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
        Some(raw) => class_repository::resolve_sort_column(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort field: {raw}")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match &input.sort_direction {
        // Reuses `child_repository::resolve_sort_direction` rather than
        // duplicating it — same reasoning `employee_service.rs`/
        // `parent_service.rs` already documented for doing this.
        Some(raw) => resolve_sort_direction(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort direction: {raw}")))?,
        None => DEFAULT_SORT_DIRECTION,
    };

    let filter = ClassListFilter {
        search: normalize_optional(&input.search),
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = class_repository::list_classes(conn, &filter)?;
    let items_with_stats: Vec<ClassWithStats> = items
        .into_iter()
        .map(|class| to_class_with_stats(conn, class))
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok(PagedResult::new(items_with_stats, page, page_size, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::employee_repository::NewEmployee;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_employee(conn: &Connection, phone: &str, employee_type: EmployeeType, status: EmployeeStatus) -> i64 {
        employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Ben".to_string(),
                phone: phone.to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                employee_type,
                status,
                barcode_code: None,
                salary: None,
                level: None,
                hire_date: None,
            },
        )
        .unwrap()
        .id
    }

    fn active_teacher_id(conn: &Connection) -> i64 {
        create_test_employee(conn, "0550000000", EmployeeType::Teacher, EmployeeStatus::Active)
    }

    fn valid_input(teacher_id: i64) -> CreateClassInput {
        CreateClassInput {
            teacher_id,
            name: "TAHDIRI 1".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 20,
            description: None,
            school_year: "2026-2027".to_string(),
        }
    }

    #[test]
    fn creates_a_valid_class() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);

        let result = create_class(&conn, valid_input(teacher_id)).expect("should create class");

        assert_eq!(result.class.name, "TAHDIRI 1");
        assert_eq!(result.class.teacher_id, teacher_id);
        assert_eq!(result.children_count, 0);
        assert_eq!(result.available_places, 20);
    }

    #[test]
    fn rejects_a_teacher_id_that_does_not_exist() {
        let conn = setup_db();

        let result = create_class(&conn, valid_input(999));
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_non_teacher_employee_as_responsible_teacher() {
        let conn = setup_db();
        let receptionist_id = create_test_employee(&conn, "0550000000", EmployeeType::Reception, EmployeeStatus::Active);

        let result = create_class(&conn, valid_input(receptionist_id));
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_inactive_teacher_as_responsible_teacher() {
        let conn = setup_db();
        let inactive_teacher_id =
            create_test_employee(&conn, "0550000000", EmployeeType::Teacher, EmployeeStatus::Inactive);

        let result = create_class(&conn, valid_input(inactive_teacher_id));
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_an_active_teacher_as_responsible_teacher() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);

        let result = create_class(&conn, valid_input(teacher_id));
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_empty_name() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.name = "   ".to_string();

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_level() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.level = "".to_string();

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_school_year() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.school_year = "".to_string();

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_zero_capacity() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.capacity = 0;

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_capacity_over_max() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.capacity = MAX_CAPACITY + 1;

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_negative_capacity() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.capacity = -5;

        let result = create_class(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn creates_a_class_with_a_description() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let mut input = valid_input(teacher_id);
        input.description = Some("Classe pour les tout-petits".to_string());

        let result = create_class(&conn, input).unwrap();

        assert_eq!(result.class.description.as_deref(), Some("Classe pour les tout-petits"));
    }

    #[test]
    fn get_nonexistent_class_fails() {
        let conn = setup_db();
        let result = get_class_by_id(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn get_class_by_id_includes_stats() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let created = create_class(&conn, valid_input(teacher_id)).unwrap();

        let fetched = get_class_by_id(&conn, created.class.id).unwrap();

        assert_eq!(fetched.children_count, 0);
        assert_eq!(fetched.available_places, fetched.class.capacity);
    }

    #[test]
    fn update_works_and_preserves_created_at() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let created = create_class(&conn, valid_input(teacher_id)).unwrap();

        let update_input = UpdateClassInput {
            teacher_id,
            name: "TAHDIRI 1 Bis".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 22,
            description: None,
            school_year: "2026-2027".to_string(),
        };

        let updated = update_class(&conn, created.class.id, update_input).unwrap();

        assert_eq!(updated.class.name, "TAHDIRI 1 Bis");
        assert_eq!(updated.class.capacity, 22);
        assert_eq!(updated.available_places, 22);
        assert_eq!(updated.class.created_at, created.class.created_at);
    }

    #[test]
    fn update_rejects_reassigning_to_an_inactive_teacher() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let created = create_class(&conn, valid_input(teacher_id)).unwrap();
        let inactive_teacher_id =
            create_test_employee(&conn, "0551111111", EmployeeType::Teacher, EmployeeStatus::Inactive);

        let update_input = UpdateClassInput {
            teacher_id: inactive_teacher_id,
            name: created.class.name.clone(),
            level: created.class.level.clone(),
            capacity: created.class.capacity,
            description: None,
            school_year: created.class.school_year.clone(),
        };

        let result = update_class(&conn, created.class.id, update_input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_nonexistent_class_fails() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let update_input = UpdateClassInput {
            teacher_id,
            name: "TAHDIRI 1".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 20,
            description: None,
            school_year: "2026-2027".to_string(),
        };

        let result = update_class(&conn, 999, update_input);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_removes_the_class() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        let created = create_class(&conn, valid_input(teacher_id)).unwrap();

        delete_class(&conn, created.class.id).unwrap();

        assert!(matches!(get_class_by_id(&conn, created.class.id), Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_nonexistent_class_fails() {
        let conn = setup_db();
        let result = delete_class(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_classes_applies_defaults_and_returns_paged_result() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        create_class(&conn, valid_input(teacher_id)).unwrap();

        let result = list_classes(&conn, ListClassesInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].available_places, 20);
    }

    #[test]
    fn list_classes_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListClassesInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_classes(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_classes_rejects_unknown_sort_field() {
        let conn = setup_db();
        let input = ListClassesInput {
            sort_by: Some("id; DROP TABLE classes".to_string()),
            ..Default::default()
        };

        let result = list_classes(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_classes_rejects_unknown_sort_direction() {
        let conn = setup_db();
        let input = ListClassesInput {
            sort_direction: Some("sideways".to_string()),
            ..Default::default()
        };

        let result = list_classes(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_classes_search_matches_name() {
        let conn = setup_db();
        let teacher_id = active_teacher_id(&conn);
        create_class(&conn, valid_input(teacher_id)).unwrap();
        let mut other = valid_input(teacher_id);
        other.name = "Petits Loups".to_string();
        create_class(&conn, other).unwrap();

        let input = ListClassesInput {
            search: Some("Petits".to_string()),
            ..Default::default()
        };

        let result = list_classes(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].class.name, "Petits Loups");
    }
}
