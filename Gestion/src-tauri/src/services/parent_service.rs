//! Service-layer foundation for the Parent entity (Step 9.4.1). Nothing
//! outside this file's own tests calls these functions yet — no
//! `parent_commands` exists to wire them up, the same situation
//! `parent_repository.rs` was in before this service was built on top of
//! it.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::parent::Parent;
use crate::models::PagedResult;
use crate::repositories::child_repository::resolve_sort_direction;
use crate::repositories::parent_repository::{self, NewParent, ParentListFilter, UpdatedParent};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "last_name";
const DEFAULT_SORT_DIRECTION: &str = "ASC";

const MAX_PHONE_LENGTH: usize = 30;
const MAX_EMAIL_LENGTH: usize = 254;
const MAX_ADDRESS_LENGTH: usize = 500;
const MAX_PROFESSION_LENGTH: usize = 200;

/// Raw input for `create_parent`.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateParentInput {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub profession: Option<String>,
}

/// Raw input for `update_parent`. Mirrors `CreateParentInput` exactly —
/// unlike `children`, `parents` has no backend-generated immutable field
/// (no `registration_number` equivalent) to omit here.
#[derive(Debug, Deserialize)]
pub(crate) struct UpdateParentInput {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub profession: Option<String>,
}

/// Raw input for `list_parents`. Every field is optional; defaults and
/// limits are applied by this service.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListParentsInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub sort_by: Option<String>,
    pub sort_direction: Option<String>,
}

// --- Validation helpers ---
//
// `require_non_empty`/`normalize_optional`/`validate_max_length`/
// `validate_phone` below are deliberate, documented duplicates of the
// same-named private functions in `child_service.rs` (not `pub(crate)`
// there, and that file is off-limits to modify this step) — identical
// logic, applying this project's *existing* validation patterns to the
// Parent entity rather than inventing new ones (e.g. no email-format
// regex was added: there is no precedent for that anywhere in this
// codebase, so `email` gets the same free-text-with-a-length-cap
// treatment already used for `allergies`/`medical_notes`).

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
/// `child_service::validate_max_length` uses for `allergies`/`medical_notes`.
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
/// `child_service::validate_phone` (a reasonable length and a safe
/// character set: digits, spaces, `+`, `-`, parentheses), applied here to
/// an already-non-empty value (unlike `children.primary_phone`,
/// `parents.phone` is required, not optional).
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

struct ValidatedParentFields {
    first_name: String,
    last_name: String,
    phone: String,
    secondary_phone: Option<String>,
    email: Option<String>,
    address: Option<String>,
    profession: Option<String>,
}

/// Runs the domain validation shared by create and update: required
/// fields (`first_name`, `last_name`, `phone`), phone character
/// set/length for both `phone` and (if present) `secondary_phone`, and
/// length caps on the free-text optional fields.
#[allow(clippy::too_many_arguments)]
fn validate_parent_fields(
    first_name: &str,
    last_name: &str,
    phone: &str,
    secondary_phone: &Option<String>,
    email: &Option<String>,
    address: &Option<String>,
    profession: &Option<String>,
) -> Result<ValidatedParentFields, AppError> {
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
    let profession = match normalize_optional(profession) {
        Some(raw) => Some(validate_max_length("profession", &raw, MAX_PROFESSION_LENGTH)?),
        None => None,
    };

    Ok(ValidatedParentFields {
        first_name,
        last_name,
        phone,
        secondary_phone,
        email,
        address,
        profession,
    })
}

/// Validates `input` and inserts the new parent.
pub(crate) fn create_parent(conn: &Connection, input: CreateParentInput) -> Result<Parent, AppError> {
    let fields = validate_parent_fields(
        &input.first_name,
        &input.last_name,
        &input.phone,
        &input.secondary_phone,
        &input.email,
        &input.address,
        &input.profession,
    )?;

    let new_parent = NewParent {
        first_name: fields.first_name,
        last_name: fields.last_name,
        phone: fields.phone,
        secondary_phone: fields.secondary_phone,
        email: fields.email,
        address: fields.address,
        profession: fields.profession,
    };

    Ok(parent_repository::create_parent(conn, &new_parent)?)
}

/// Fetches a parent by id, returning `AppError::NotFound` if it does not exist.
pub(crate) fn get_parent_by_id(conn: &Connection, id: i64) -> Result<Parent, AppError> {
    parent_repository::get_parent_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("parent {id} not found")))
}

/// Validates `input` with the same rules as creation and overwrites the
/// parent's editable fields. Never creates a new row: an unknown `id`
/// yields `AppError::NotFound`.
pub(crate) fn update_parent(
    conn: &Connection,
    id: i64,
    input: UpdateParentInput,
) -> Result<Parent, AppError> {
    let fields = validate_parent_fields(
        &input.first_name,
        &input.last_name,
        &input.phone,
        &input.secondary_phone,
        &input.email,
        &input.address,
        &input.profession,
    )?;

    let updated = UpdatedParent {
        first_name: fields.first_name,
        last_name: fields.last_name,
        phone: fields.phone,
        secondary_phone: fields.secondary_phone,
        email: fields.email,
        address: fields.address,
        profession: fields.profession,
    };

    parent_repository::update_parent(conn, id, &updated)?
        .ok_or_else(|| AppError::NotFound(format!("parent {id} not found")))
}

/// Deletes a parent. No new delete behavior is introduced here — this is
/// a thin translation of `parent_repository::delete_parent`'s existing
/// `bool` (found/not-found) result into this project's usual
/// `AppError::NotFound` convention, exactly the way `get_parent_by_id`/
/// `update_parent` above (and `child_service::get_child`) already do for
/// an unknown id. The repository's own hard-delete behavior — and its
/// documented departure from rule 38 — is unchanged and un-added-to here.
pub(crate) fn delete_parent(conn: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = parent_repository::delete_parent(conn, id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("parent {id} not found")));
    }
    Ok(())
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns one
/// page of parents.
pub(crate) fn list_parents(conn: &Connection, input: ListParentsInput) -> Result<PagedResult<Parent>, AppError> {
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
        Some(raw) => parent_repository::resolve_sort_column(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort field: {raw}")))?,
        None => DEFAULT_SORT_COLUMN,
    };

    let sort_direction = match &input.sort_direction {
        // Reuses `child_repository::resolve_sort_direction` rather than
        // duplicating it: that function is already `pub(crate)` and
        // entity-agnostic (it only parses "asc"/"desc" strings — nothing
        // children-specific about it), so importing it is reuse, not a
        // new pattern. `parent_repository.rs` deliberately never defined
        // its own copy for exactly this reason (see Step 9.3.1).
        Some(raw) => resolve_sort_direction(raw)
            .ok_or_else(|| AppError::Validation(format!("invalid sort direction: {raw}")))?,
        None => DEFAULT_SORT_DIRECTION,
    };

    let filter = ParentListFilter {
        search: normalize_optional(&input.search),
        sort_column,
        sort_direction,
        page,
        page_size,
    };

    let (items, total_items) = parent_repository::list_parents(conn, &filter)?;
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

    fn valid_input() -> CreateParentInput {
        CreateParentInput {
            first_name: "Jean".to_string(),
            last_name: "Doe".to_string(),
            phone: "0550000000".to_string(),
            secondary_phone: None,
            email: None,
            address: None,
            profession: None,
        }
    }

    #[test]
    fn creates_a_valid_parent() {
        let conn = setup_db();

        let parent = create_parent(&conn, valid_input()).expect("should create parent");

        assert_eq!(parent.first_name, "Jean");
        assert_eq!(parent.last_name, "Doe");
        assert_eq!(parent.phone, "0550000000");
    }

    #[test]
    fn rejects_empty_first_name() {
        let conn = setup_db();
        let mut input = valid_input();
        input.first_name = "   ".to_string();

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_last_name() {
        let conn = setup_db();
        let mut input = valid_input();
        input.last_name = "".to_string();

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_phone() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "   ".to_string();

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_with_invalid_characters() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "call-me@0550".to_string();

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = "0".repeat(MAX_PHONE_LENGTH + 1);

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_invalid_secondary_phone() {
        let conn = setup_db();
        let mut input = valid_input();
        input.secondary_phone = Some("not-a-phone!".to_string());

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_email_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.email = Some(format!("{}@example.com", "a".repeat(MAX_EMAIL_LENGTH)));

        let result = create_parent(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn creates_a_parent_with_all_optional_fields() {
        let conn = setup_db();
        let mut input = valid_input();
        input.secondary_phone = Some("0660000000".to_string());
        input.email = Some("jean.doe@example.com".to_string());
        input.address = Some("12 Rue Example".to_string());
        input.profession = Some("Ingénieur".to_string());

        let parent = create_parent(&conn, input).expect("should create parent");

        assert_eq!(parent.secondary_phone.as_deref(), Some("0660000000"));
        assert_eq!(parent.email.as_deref(), Some("jean.doe@example.com"));
        assert_eq!(parent.address.as_deref(), Some("12 Rue Example"));
        assert_eq!(parent.profession.as_deref(), Some("Ingénieur"));
    }

    #[test]
    fn get_nonexistent_parent_fails() {
        let conn = setup_db();
        let result = get_parent_by_id(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn update_works_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_parent(&conn, valid_input()).unwrap();

        let update_input = UpdateParentInput {
            first_name: "Jeanne".to_string(),
            last_name: created.last_name.clone(),
            phone: created.phone.clone(),
            secondary_phone: None,
            email: None,
            address: None,
            profession: None,
        };

        let updated = update_parent(&conn, created.id, update_input).unwrap();

        assert_eq!(updated.first_name, "Jeanne");
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_nonexistent_parent_fails() {
        let conn = setup_db();
        let update_input = UpdateParentInput {
            first_name: "Jean".to_string(),
            last_name: "Doe".to_string(),
            phone: "0550000000".to_string(),
            secondary_phone: None,
            email: None,
            address: None,
            profession: None,
        };

        let result = update_parent(&conn, 999, update_input);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_removes_the_parent() {
        let conn = setup_db();
        let created = create_parent(&conn, valid_input()).unwrap();

        delete_parent(&conn, created.id).unwrap();

        assert!(matches!(get_parent_by_id(&conn, created.id), Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_nonexistent_parent_fails() {
        let conn = setup_db();
        let result = delete_parent(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_parents_applies_defaults_and_returns_paged_result() {
        let conn = setup_db();
        create_parent(&conn, valid_input()).unwrap();

        let result = list_parents(&conn, ListParentsInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
    }

    #[test]
    fn list_parents_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListParentsInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_parents(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_parents_rejects_unknown_sort_field() {
        let conn = setup_db();
        let input = ListParentsInput {
            sort_by: Some("id; DROP TABLE parents".to_string()),
            ..Default::default()
        };

        let result = list_parents(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_parents_rejects_unknown_sort_direction() {
        let conn = setup_db();
        let input = ListParentsInput {
            sort_direction: Some("sideways".to_string()),
            ..Default::default()
        };

        let result = list_parents(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_parents_search_matches_name() {
        let conn = setup_db();
        create_parent(&conn, valid_input()).unwrap();
        let mut other = valid_input();
        other.first_name = "Sara".to_string();
        other.last_name = "Ben".to_string();
        other.phone = "0551111111".to_string();
        create_parent(&conn, other).unwrap();

        let input = ListParentsInput {
            search: Some("Sara Ben".to_string()),
            ..Default::default()
        };

        let result = list_parents(&conn, input).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].first_name, "Sara");
    }
}
