//! Service-layer foundation for child-parent relationships (Step 9.4.3).
//! Nothing outside this file's own tests calls these functions yet — no
//! `child_parent_commands` exists to wire them up, the same situation
//! `child_parent_repository.rs` was in before this service was built on
//! top of it.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::child_parent::ChildParent;
use crate::repositories::child_parent_repository::{self, NewChildParent};

const MAX_RELATION_LENGTH: usize = 50;

/// Raw input for `add_parent_to_child`.
#[derive(Debug, Deserialize)]
pub(crate) struct AddParentToChildInput {
    pub child_id: i64,
    pub parent_id: i64,
    pub relation: String,
}

// --- Validation helpers ---
//
// Duplicated (not imported) from `parent_document_service.rs`/
// `parent_service.rs`/`child_service.rs`: private in all three, and all
// three are off-limits to modify this step — the same documented
// tradeoff repeated a fourth time now (see `parent_document_service.rs`'s
// own note on this).

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

/// Same pattern used for `document_type` in `parent_document_service.rs`:
/// a length cap only. `relation` deliberately stays free text here too,
/// not a closed enum — `child_parent_repository.rs`'s own doc comment
/// already decided this ("Father"/"Mother"/"Guardian" were given as
/// *examples*, not a closed list, in the migration that created this
/// table), so this service does not introduce a stricter check the
/// schema and repository don't back.
fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Validates `input` and links `child_id` to `parent_id` with `relation`.
/// Neither `child_id` nor `parent_id` is pre-checked for existence here —
/// an unknown one is rejected by `child_parents`' own foreign keys at the
/// database level and surfaces as `AppError::Database`, the same way an
/// unknown `parent_id` is handled in
/// `parent_document_service::create_parent_document` (which cites the
/// same precedent: `child_service::create_child`'s handling of a
/// duplicate `registration_number`). The `UNIQUE(child_id, parent_id,
/// relation)` constraint is handled the same way — no special catching,
/// consistent with how every other database constraint in this project
/// is left to surface as `AppError::Database` unless there is already a
/// precedent for turning it into something friendlier.
pub(crate) fn add_parent_to_child(conn: &Connection, input: AddParentToChildInput) -> Result<ChildParent, AppError> {
    let relation = validate_max_length(
        "relation",
        &require_non_empty("relation", &input.relation)?,
        MAX_RELATION_LENGTH,
    )?;

    let new_link = NewChildParent {
        child_id: input.child_id,
        parent_id: input.parent_id,
        relation,
    };

    Ok(child_parent_repository::add_parent_to_child(conn, &new_link)?)
}

/// Returns every parent/guardian relationship linked to one child. No
/// existence check on `child_id` — an unknown id simply yields an empty
/// list, exactly like `child_parent_repository::get_child_parents` itself.
pub(crate) fn get_child_parents(conn: &Connection, child_id: i64) -> Result<Vec<ChildParent>, AppError> {
    Ok(child_parent_repository::get_child_parents(conn, child_id)?)
}

/// Returns every child relationship linked to one parent. Same unchecked
/// -existence reasoning as `get_child_parents` above.
pub(crate) fn get_parent_children(conn: &Connection, parent_id: i64) -> Result<Vec<ChildParent>, AppError> {
    Ok(child_parent_repository::get_parent_children(conn, parent_id)?)
}

/// Removes one child-parent link. No new delete behavior is introduced
/// here: this only translates the repository's existing `bool`
/// (found/not-found) result into this project's `AppError::NotFound`
/// convention, the same translation `parent_service::delete_parent`/
/// `parent_document_service::delete_parent_document` already do. The
/// child, the parent, and the parent's documents are never at risk: as
/// documented on `child_parent_repository::remove_parent_from_child`
/// itself (and verified there by a dedicated test), this table's foreign
/// keys only cascade *into* it, never out of it, so this function is
/// structurally incapable of deleting anything but the one
/// `child_parents` row.
pub(crate) fn remove_parent_from_child(conn: &Connection, child_parent_id: i64) -> Result<(), AppError> {
    let removed = child_parent_repository::remove_parent_from_child(conn, child_parent_id)?;
    if !removed {
        return Err(AppError::NotFound(format!(
            "child-parent relationship {child_parent_id} not found"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::parent_repository::{self, NewParent};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection, last_name: &str) -> i64 {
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
                class_id: None,
            },
        )
        .unwrap()
        .id
    }

    fn create_test_parent(conn: &Connection, last_name: &str) -> i64 {
        parent_repository::create_parent(
            conn,
            &NewParent {
                first_name: "Ali".to_string(),
                last_name: last_name.to_string(),
                phone: "0550000000".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                profession: None,
            },
        )
        .unwrap()
        .id
    }

    fn valid_input(child_id: i64, parent_id: i64) -> AddParentToChildInput {
        AddParentToChildInput {
            child_id,
            parent_id,
            relation: "Father".to_string(),
        }
    }

    #[test]
    fn adds_a_valid_relationship() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");

        let link = add_parent_to_child(&conn, valid_input(child_id, parent_id)).expect("should create link");

        assert_eq!(link.child_id, child_id);
        assert_eq!(link.parent_id, parent_id);
        assert_eq!(link.relation, "Father");
    }

    #[test]
    fn rejects_empty_relation() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        let mut input = valid_input(child_id, parent_id);
        input.relation = "   ".to_string();

        let result = add_parent_to_child(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_relation_over_max_length() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        let mut input = valid_input(child_id, parent_id);
        input.relation = "a".repeat(MAX_RELATION_LENGTH + 1);

        let result = add_parent_to_child(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_duplicate_relation() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        add_parent_to_child(&conn, valid_input(child_id, parent_id)).unwrap();

        let result = add_parent_to_child(&conn, valid_input(child_id, parent_id));

        assert!(result.is_err(), "the UNIQUE(child_id, parent_id, relation) constraint should reject this");
    }

    #[test]
    fn get_child_parents_returns_only_that_childs_relationships() {
        let mut conn = setup_db();
        let ahmed = create_test_child(&mut conn, "Doe");
        let sami = create_test_child(&mut conn, "Ben");
        let ali = create_test_parent(&conn, "Doe");
        let sara = create_test_parent(&conn, "Bra");

        add_parent_to_child(&conn, AddParentToChildInput { child_id: ahmed, parent_id: ali, relation: "Father".to_string() }).unwrap();
        add_parent_to_child(&conn, AddParentToChildInput { child_id: ahmed, parent_id: sara, relation: "Mother".to_string() }).unwrap();
        add_parent_to_child(&conn, AddParentToChildInput { child_id: sami, parent_id: ali, relation: "Guardian".to_string() }).unwrap();

        let ahmed_parents = get_child_parents(&conn, ahmed).unwrap();

        assert_eq!(ahmed_parents.len(), 2);
        assert!(ahmed_parents.iter().all(|link| link.child_id == ahmed));
    }

    #[test]
    fn get_child_parents_returns_empty_vec_when_none_exist() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");

        assert!(get_child_parents(&conn, child_id).unwrap().is_empty());
    }

    #[test]
    fn get_parent_children_returns_only_that_parents_relationships() {
        let mut conn = setup_db();
        let ahmed = create_test_child(&mut conn, "Doe");
        let sami = create_test_child(&mut conn, "Ben");
        let ali = create_test_parent(&conn, "Doe");

        add_parent_to_child(&conn, AddParentToChildInput { child_id: ahmed, parent_id: ali, relation: "Father".to_string() }).unwrap();
        add_parent_to_child(&conn, AddParentToChildInput { child_id: sami, parent_id: ali, relation: "Guardian".to_string() }).unwrap();

        let ali_children = get_parent_children(&conn, ali).unwrap();

        assert_eq!(ali_children.len(), 2);
        assert!(ali_children.iter().all(|link| link.parent_id == ali));
    }

    #[test]
    fn get_parent_children_returns_empty_vec_when_none_exist() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn, "Doe");

        assert!(get_parent_children(&conn, parent_id).unwrap().is_empty());
    }

    #[test]
    fn remove_parent_from_child_removes_the_row() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        let link = add_parent_to_child(&conn, valid_input(child_id, parent_id)).unwrap();

        remove_parent_from_child(&conn, link.id).unwrap();

        assert!(get_child_parents(&conn, child_id).unwrap().is_empty());
    }

    #[test]
    fn remove_nonexistent_relationship_fails() {
        let conn = setup_db();
        let result = remove_parent_from_child(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn remove_parent_from_child_never_deletes_the_child_or_parent() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        let link = add_parent_to_child(&conn, valid_input(child_id, parent_id)).unwrap();

        remove_parent_from_child(&conn, link.id).unwrap();

        assert!(child_repository::find_by_id(&conn, child_id).unwrap().is_some(), "child must still exist");
        assert!(parent_repository::get_parent_by_id(&conn, parent_id).unwrap().is_some(), "parent must still exist");
    }
}
