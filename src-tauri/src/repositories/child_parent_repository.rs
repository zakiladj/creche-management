//! Repository-only foundation for child-parent relationships (Step
//! 9.3.3). Nothing outside this file's own tests calls these functions
//! yet — no service/commands exist to wire them up, the same situation
//! `parent_repository.rs`/`parent_document_repository.rs` were in before
//! their own service layers.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::child_parent::ChildParent;

const SELECT_COLUMNS: &str = "id, child_id, parent_id, relation, created_at";

/// Already-validated data ready to be inserted. Built by the service
/// layer. `relation` stays plain `String` here too (see
/// `models::child_parent::ChildParent`'s doc comment) — this repository
/// does not constrain it to a fixed set of values.
pub(crate) struct NewChildParent {
    pub child_id: i64,
    pub parent_id: i64,
    pub relation: String,
}

fn map_row_to_child_parent(row: &Row) -> rusqlite::Result<ChildParent> {
    Ok(ChildParent {
        id: row.get(0)?,
        child_id: row.get(1)?,
        parent_id: row.get(2)?,
        relation: row.get(3)?,
        created_at: row.get(4)?,
    })
}

/// Links a child to a parent/guardian with a given relation (e.g.
/// "Father", "Mother", "Guardian"). `created_at` is set to the current UTC
/// time via SQLite's own `strftime`, the same convention as every other
/// repository in this project. Never bypasses the `UNIQUE(child_id,
/// parent_id, relation)` constraint from migration 0004 — a duplicate
/// triple surfaces as a plain `rusqlite::Error` from `execute`, exactly
/// like any other constraint violation elsewhere in this codebase;
/// turning it into a friendly message is a future service layer's job,
/// not this repository's (rule 35).
pub(crate) fn add_parent_to_child(conn: &Connection, data: &NewChildParent) -> rusqlite::Result<ChildParent> {
    conn.execute(
        "INSERT INTO child_parents (child_id, parent_id, relation, created_at)
         VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (&data.child_id, &data.parent_id, &data.relation),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM child_parents WHERE id = ?1"),
        [id],
        map_row_to_child_parent,
    )
}

/// Returns every parent/guardian relationship linked to one child, oldest
/// first. Not paginated, same reasoning as
/// `parent_document_repository::get_parent_documents`: the number of
/// parents linked to one child is inherently small.
pub(crate) fn get_child_parents(conn: &Connection, child_id: i64) -> rusqlite::Result<Vec<ChildParent>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM child_parents WHERE child_id = ?1 ORDER BY id ASC"
    ))?;

    let relationships = statement
        .query_map([child_id], map_row_to_child_parent)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(relationships)
}

/// Returns every child relationship linked to one parent, oldest first.
/// Same unpaginated reasoning as `get_child_parents` above.
pub(crate) fn get_parent_children(conn: &Connection, parent_id: i64) -> rusqlite::Result<Vec<ChildParent>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM child_parents WHERE parent_id = ?1 ORDER BY id ASC"
    ))?;

    let relationships = statement
        .query_map([parent_id], map_row_to_child_parent)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(relationships)
}

/// Removes one child-parent link by its own id. Only ever deletes the
/// `child_parents` row itself: the child, the parent, and any of the
/// parent's documents are never touched by this function — there is
/// nothing in this table's foreign keys that could cascade *outward* to
/// `children`/`parents`/`parent_documents` (their `ON DELETE CASCADE`
/// only flows from a deleted `children`/`parents` row *into*
/// `child_parents`, never the reverse), so a plain single-table `DELETE`
/// here is inherently safe.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if
/// `child_parent_id` did not exist.
pub(crate) fn remove_parent_from_child(conn: &Connection, child_parent_id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM child_parents WHERE id = ?1", [child_parent_id])?;
    Ok(affected > 0)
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

    #[test]
    fn add_parent_to_child_inserts_and_returns_the_row() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");

        let link = add_parent_to_child(
            &conn,
            &NewChildParent {
                child_id,
                parent_id,
                relation: "Father".to_string(),
            },
        )
        .unwrap();

        assert_eq!(link.child_id, child_id);
        assert_eq!(link.parent_id, parent_id);
        assert_eq!(link.relation, "Father");
        assert!(!link.created_at.is_empty());
    }

    #[test]
    fn add_parent_to_child_rejects_a_duplicate_relation() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");

        add_parent_to_child(
            &conn,
            &NewChildParent {
                child_id,
                parent_id,
                relation: "Father".to_string(),
            },
        )
        .unwrap();

        let result = add_parent_to_child(
            &conn,
            &NewChildParent {
                child_id,
                parent_id,
                relation: "Father".to_string(),
            },
        );

        assert!(result.is_err(), "the UNIQUE(child_id, parent_id, relation) constraint should reject this");
    }

    #[test]
    fn get_child_parents_returns_only_that_childs_relationships() {
        let mut conn = setup_db();
        let ahmed = create_test_child(&mut conn, "Doe");
        let sami = create_test_child(&mut conn, "Ben");
        let ali = create_test_parent(&conn, "Doe");
        let sara = create_test_parent(&conn, "Bra");

        add_parent_to_child(&conn, &NewChildParent { child_id: ahmed, parent_id: ali, relation: "Father".to_string() }).unwrap();
        add_parent_to_child(&conn, &NewChildParent { child_id: ahmed, parent_id: sara, relation: "Mother".to_string() }).unwrap();
        add_parent_to_child(&conn, &NewChildParent { child_id: sami, parent_id: ali, relation: "Guardian".to_string() }).unwrap();

        let ahmed_parents = get_child_parents(&conn, ahmed).unwrap();

        assert_eq!(ahmed_parents.len(), 2);
        assert!(ahmed_parents.iter().all(|link| link.child_id == ahmed));
        assert!(ahmed_parents.iter().any(|link| link.parent_id == ali && link.relation == "Father"));
        assert!(ahmed_parents.iter().any(|link| link.parent_id == sara && link.relation == "Mother"));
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
        let sara = create_test_parent(&conn, "Bra");

        add_parent_to_child(&conn, &NewChildParent { child_id: ahmed, parent_id: ali, relation: "Father".to_string() }).unwrap();
        add_parent_to_child(&conn, &NewChildParent { child_id: sami, parent_id: ali, relation: "Guardian".to_string() }).unwrap();
        add_parent_to_child(&conn, &NewChildParent { child_id: ahmed, parent_id: sara, relation: "Mother".to_string() }).unwrap();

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
        let link = add_parent_to_child(&conn, &NewChildParent { child_id, parent_id, relation: "Father".to_string() }).unwrap();

        let removed = remove_parent_from_child(&conn, link.id).unwrap();

        assert!(removed);
        assert!(get_child_parents(&conn, child_id).unwrap().is_empty());
    }

    #[test]
    fn remove_parent_from_child_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!remove_parent_from_child(&conn, 999).unwrap());
    }

    #[test]
    fn remove_parent_from_child_never_deletes_the_child_parent_or_documents() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let parent_id = create_test_parent(&conn, "Doe");
        crate::repositories::parent_document_repository::create_parent_document(
            &conn,
            &crate::repositories::parent_document_repository::NewParentDocument {
                parent_id,
                document_type: "ID_CARD".to_string(),
                file_path: "documents/parents/1/id.pdf".to_string(),
            },
        )
        .unwrap();
        let link = add_parent_to_child(&conn, &NewChildParent { child_id, parent_id, relation: "Father".to_string() }).unwrap();

        remove_parent_from_child(&conn, link.id).unwrap();

        assert!(child_repository::find_by_id(&conn, child_id).unwrap().is_some(), "child must still exist");
        assert!(parent_repository::get_parent_by_id(&conn, parent_id).unwrap().is_some(), "parent must still exist");
        let remaining_documents: i64 = conn
            .query_row("SELECT COUNT(*) FROM parent_documents WHERE parent_id = ?1", [parent_id], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining_documents, 1, "parent documents must be untouched");
    }
}
