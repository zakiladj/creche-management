//! Repository-only foundation for parent documents (Step 9.3.2). Nothing
//! outside this file's own tests calls these functions yet — no
//! `parent_document_service`/commands exist to wire them up, the same
//! situation `parent_repository.rs` was in before Step 9.3.1 ships a
//! service on top of it.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::parent_document::ParentDocument;

const SELECT_COLUMNS: &str = "id, parent_id, document_type, file_path, created_at";

/// Already-validated data ready to be inserted. Built by the service layer.
/// Files are stored on disk, never as a SQLite BLOB (rule 33/57/67) —
/// `file_path` only records where the file lives; this repository never
/// touches the filesystem itself.
pub(crate) struct NewParentDocument {
    pub parent_id: i64,
    pub document_type: String,
    pub file_path: String,
}

fn map_row_to_parent_document(row: &Row) -> rusqlite::Result<ParentDocument> {
    Ok(ParentDocument {
        id: row.get(0)?,
        parent_id: row.get(1)?,
        document_type: row.get(2)?,
        file_path: row.get(3)?,
        created_at: row.get(4)?,
    })
}

/// Inserts a new parent document. `created_at` is set to the current UTC
/// time via SQLite's own `strftime`, the same convention as
/// `parent_repository::create_parent`/`child_repository::insert_child`.
pub(crate) fn create_parent_document(
    conn: &Connection,
    data: &NewParentDocument,
) -> rusqlite::Result<ParentDocument> {
    conn.execute(
        "INSERT INTO parent_documents (parent_id, document_type, file_path, created_at)
         VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (&data.parent_id, &data.document_type, &data.file_path),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM parent_documents WHERE id = ?1"),
        [id],
        map_row_to_parent_document,
    )
}

/// Fetches a single document by id, or `Ok(None)` if it does not exist —
/// same `Option<T>` convention as `parent_repository::get_parent_by_id`.
pub(crate) fn get_document_by_id(conn: &Connection, document_id: i64) -> rusqlite::Result<Option<ParentDocument>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM parent_documents WHERE id = ?1"),
        [document_id],
        map_row_to_parent_document,
    )
    .optional()
}

/// Returns every document belonging to one parent, oldest first. Not
/// paginated on purpose — unlike `children`/`parents`, the number of
/// documents attached to a single parent is inherently small, so there is
/// no `LIMIT`/`OFFSET` machinery here (keeping this function simple, per
/// this step's own instructions, rather than adding pagination no caller
/// needs yet).
pub(crate) fn get_parent_documents(conn: &Connection, parent_id: i64) -> rusqlite::Result<Vec<ParentDocument>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM parent_documents WHERE parent_id = ?1 ORDER BY id ASC"
    ))?;

    let documents = statement
        .query_map([parent_id], map_row_to_parent_document)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(documents)
}

/// Hard-deletes one document row. This never touches the file on disk that
/// `file_path` points to — removing that file is orchestration/business
/// logic that belongs in a future `parent_document_service`, not here
/// (mirrors this project's `commands → services → repositories` layering:
/// repositories only ever talk to SQLite). Does not bypass any foreign
/// key: `parent_documents.parent_id` is the *referencing* side of its
/// relationship to `parents`, so deleting a document row here never
/// triggers or requires a cascade in either direction.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if `document_id`
/// did not exist.
pub(crate) fn delete_parent_document(conn: &Connection, document_id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM parent_documents WHERE id = ?1", [document_id])?;
    Ok(affected > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::parent_repository::{self, NewParent};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_parent(conn: &Connection) -> i64 {
        parent_repository::create_parent(
            conn,
            &NewParent {
                first_name: "Jean".to_string(),
                last_name: "Doe".to_string(),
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

    fn sample_new_document(parent_id: i64) -> NewParentDocument {
        NewParentDocument {
            parent_id,
            document_type: "ID_CARD".to_string(),
            file_path: "documents/parents/1/id-card.pdf".to_string(),
        }
    }

    #[test]
    fn create_parent_document_inserts_and_returns_the_row() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let document = create_parent_document(&conn, &sample_new_document(parent_id)).unwrap();

        assert_eq!(document.parent_id, parent_id);
        assert_eq!(document.document_type, "ID_CARD");
        assert_eq!(document.file_path, "documents/parents/1/id-card.pdf");
        assert!(!document.created_at.is_empty());
    }

    #[test]
    fn get_document_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_document_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_document_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let created = create_parent_document(&conn, &sample_new_document(parent_id)).unwrap();

        let fetched = get_document_by_id(&conn, created.id).unwrap().expect("document exists");

        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.document_type, "ID_CARD");
    }

    #[test]
    fn get_parent_documents_returns_only_that_parents_documents() {
        let conn = setup_db();
        let parent_a = create_test_parent(&conn);
        let parent_b = parent_repository::create_parent(
            &conn,
            &NewParent {
                first_name: "Marie".to_string(),
                last_name: "Doe".to_string(),
                phone: "0551111111".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                profession: None,
            },
        )
        .unwrap()
        .id;

        create_parent_document(&conn, &sample_new_document(parent_a)).unwrap();
        create_parent_document(
            &conn,
            &NewParentDocument {
                parent_id: parent_a,
                document_type: "PROOF_OF_ADDRESS".to_string(),
                file_path: "documents/parents/1/proof-of-address.pdf".to_string(),
            },
        )
        .unwrap();
        create_parent_document(&conn, &sample_new_document(parent_b)).unwrap();

        let parent_a_documents = get_parent_documents(&conn, parent_a).unwrap();
        let parent_b_documents = get_parent_documents(&conn, parent_b).unwrap();

        assert_eq!(parent_a_documents.len(), 2);
        assert_eq!(parent_b_documents.len(), 1);
        assert!(parent_a_documents.iter().all(|doc| doc.parent_id == parent_a));
    }

    #[test]
    fn get_parent_documents_returns_empty_vec_when_none_exist() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        assert!(get_parent_documents(&conn, parent_id).unwrap().is_empty());
    }

    #[test]
    fn delete_parent_document_removes_the_row() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let created = create_parent_document(&conn, &sample_new_document(parent_id)).unwrap();

        let deleted = delete_parent_document(&conn, created.id).unwrap();

        assert!(deleted);
        assert!(get_document_by_id(&conn, created.id).unwrap().is_none());
    }

    #[test]
    fn delete_parent_document_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!delete_parent_document(&conn, 999).unwrap());
    }

    #[test]
    fn deleting_one_document_does_not_affect_another() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let first = create_parent_document(&conn, &sample_new_document(parent_id)).unwrap();
        let second = create_parent_document(&conn, &sample_new_document(parent_id)).unwrap();

        delete_parent_document(&conn, first.id).unwrap();

        assert!(get_document_by_id(&conn, first.id).unwrap().is_none());
        assert!(get_document_by_id(&conn, second.id).unwrap().is_some());
    }
}
