//! Repository-only foundation for the Parents module (Step 9.3.1). Nothing
//! outside this file's own tests calls these functions yet — no
//! `parent_service`/`parent_commands` exists to wire them up, the same
//! situation `child_repository::count_all`/`count_active` were in before
//! Step 8.2.1 wired those up.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::parent::Parent;

/// Columns allowed in `ORDER BY`, mapped to themselves — same whitelist
/// pattern as `child_repository::ALLOWED_SORT_COLUMNS` (rule 40). Nothing
/// outside this list is ever interpolated into SQL.
const ALLOWED_SORT_COLUMNS: &[&str] = &["first_name", "last_name", "phone", "created_at"];

const SELECT_COLUMNS: &str =
    "id, first_name, last_name, phone, secondary_phone, email, address, profession, created_at, updated_at";

/// Already-validated data ready to be inserted. Built by the service layer.
pub(crate) struct NewParent {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub profession: Option<String>,
}

/// Already-validated data ready to overwrite a parent's editable fields.
pub(crate) struct UpdatedParent {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub profession: Option<String>,
}

/// Already-validated listing parameters, matching
/// `child_repository::ChildListFilter`'s shape. `sort_column`/
/// `sort_direction` are guaranteed (by construction, via
/// `resolve_sort_column`/`child_repository::resolve_sort_direction`) to be
/// one of the static whitelisted strings — never raw frontend input.
pub(crate) struct ParentListFilter {
    pub search: Option<String>,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// Resolves a frontend-supplied sort field name against the fixed column
/// whitelist. Returns `None` for anything not in the list.
pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS.iter().copied().find(|&column| column == name)
}

fn map_row_to_parent(row: &Row) -> rusqlite::Result<Parent> {
    Ok(Parent {
        id: row.get(0)?,
        first_name: row.get(1)?,
        last_name: row.get(2)?,
        phone: row.get(3)?,
        secondary_phone: row.get(4)?,
        email: row.get(5)?,
        address: row.get(6)?,
        profession: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

/// Escapes `%`, `_` and the escape character itself so a search term is
/// matched literally rather than as a `LIKE` pattern. Duplicated from
/// `child_repository::escape_like` (private there, and the Children
/// repository is off-limits to modify this step) rather than shared —
/// a future cleanup step could hoist this into a small shared module.
fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Inserts a new parent. `created_at`/`updated_at` are set to the current
/// UTC time via SQLite's own `strftime`, the same convention as
/// `child_repository::insert_child`.
pub(crate) fn create_parent(conn: &Connection, data: &NewParent) -> rusqlite::Result<Parent> {
    conn.execute(
        "INSERT INTO parents (
            first_name, last_name, phone, secondary_phone, email, address, profession,
            created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            &data.first_name,
            &data.last_name,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.address,
            &data.profession,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM parents WHERE id = ?1"),
        [id],
        map_row_to_parent,
    )
}

/// Fetches a single parent by id, or `Ok(None)` if it does not exist.
pub(crate) fn get_parent_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Parent>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM parents WHERE id = ?1"),
        [id],
        map_row_to_parent,
    )
    .optional()
}

/// Overwrites a parent's editable fields and bumps `updated_at`. Returns
/// `Ok(None)` (without writing anything) if `id` does not exist — this
/// never creates a new row.
pub(crate) fn update_parent(
    conn: &Connection,
    id: i64,
    data: &UpdatedParent,
) -> rusqlite::Result<Option<Parent>> {
    let affected = conn.execute(
        "UPDATE parents SET
            first_name = ?1,
            last_name = ?2,
            phone = ?3,
            secondary_phone = ?4,
            email = ?5,
            address = ?6,
            profession = ?7,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?8",
        (
            &data.first_name,
            &data.last_name,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.address,
            &data.profession,
            id,
        ),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_parent_by_id(conn, id)
}

/// Hard-deletes a parent. Unlike `children` (rule 38: archived, never hard
/// deleted), `parents` has no status/lifecycle column — a deliberate
/// schema decision already made in Step 9.1 — so there is no "archived"
/// state to move into here; deletion is the only removal path this table
/// supports. Foreign keys are never bypassed: `parent_documents.parent_id`
/// and `child_parents.parent_id` both use `ON DELETE CASCADE` (migration
/// 0004), so deleting a parent also removes their documents and any
/// child-parent links purely through SQLite's own FK enforcement — this
/// function never manually pre-deletes those rows itself.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if `id` did not
/// exist.
pub(crate) fn delete_parent(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM parents WHERE id = ?1", [id])?;
    Ok(affected > 0)
}

/// Returns one page of parents matching `filter`, plus the total number of
/// matching rows (before pagination) — same shape as
/// `child_repository::list_children`.
pub(crate) fn list_parents(
    conn: &Connection,
    filter: &ParentListFilter,
) -> rusqlite::Result<(Vec<Parent>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(search) = &filter.search {
        let pattern = format!("%{}%", escape_like(search));
        conditions.push(
            "(first_name LIKE ?? ESCAPE '\\' \
              OR last_name LIKE ?? ESCAPE '\\' \
              OR phone LIKE ?? ESCAPE '\\' \
              OR (first_name || ' ' || last_name) LIKE ?? ESCAPE '\\')"
                .replace("??", "?"),
        );
        for _ in 0..4 {
            params.push(Box::new(pattern.clone()));
        }
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) FROM parents {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {SELECT_COLUMNS} FROM parents {where_clause} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_parent,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn sample_new_parent() -> NewParent {
        NewParent {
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
    fn create_parent_inserts_and_returns_the_row() {
        let conn = setup_db();

        let parent = create_parent(&conn, &sample_new_parent()).unwrap();

        assert_eq!(parent.first_name, "Jean");
        assert_eq!(parent.last_name, "Doe");
        assert_eq!(parent.phone, "0550000000");
        assert_eq!(parent.secondary_phone, None);
        assert!(!parent.created_at.is_empty());
        assert_eq!(parent.created_at, parent.updated_at);
    }

    #[test]
    fn create_parent_stores_optional_fields() {
        let conn = setup_db();
        let mut input = sample_new_parent();
        input.secondary_phone = Some("0660000000".to_string());
        input.email = Some("jean.doe@example.com".to_string());
        input.address = Some("12 Rue Example".to_string());
        input.profession = Some("Ingénieur".to_string());

        let parent = create_parent(&conn, &input).unwrap();

        assert_eq!(parent.secondary_phone.as_deref(), Some("0660000000"));
        assert_eq!(parent.email.as_deref(), Some("jean.doe@example.com"));
        assert_eq!(parent.address.as_deref(), Some("12 Rue Example"));
        assert_eq!(parent.profession.as_deref(), Some("Ingénieur"));
    }

    #[test]
    fn get_parent_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_parent_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_parent_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let created = create_parent(&conn, &sample_new_parent()).unwrap();

        let fetched = get_parent_by_id(&conn, created.id).unwrap().expect("parent exists");

        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.first_name, "Jean");
    }

    #[test]
    fn update_parent_overwrites_fields_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_parent(&conn, &sample_new_parent()).unwrap();

        let update = UpdatedParent {
            first_name: "Jeanne".to_string(),
            last_name: "Doe".to_string(),
            phone: "0551111111".to_string(),
            secondary_phone: Some("0661111111".to_string()),
            email: Some("jeanne.doe@example.com".to_string()),
            address: None,
            profession: None,
        };

        let updated = update_parent(&conn, created.id, &update).unwrap().expect("parent exists");

        assert_eq!(updated.first_name, "Jeanne");
        assert_eq!(updated.phone, "0551111111");
        assert_eq!(updated.secondary_phone.as_deref(), Some("0661111111"));
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_parent_returns_none_for_unknown_id() {
        let conn = setup_db();
        let update = UpdatedParent {
            first_name: "Jean".to_string(),
            last_name: "Doe".to_string(),
            phone: "0550000000".to_string(),
            secondary_phone: None,
            email: None,
            address: None,
            profession: None,
        };

        assert!(update_parent(&conn, 999, &update).unwrap().is_none());
    }

    #[test]
    fn delete_parent_removes_the_row() {
        let conn = setup_db();
        let created = create_parent(&conn, &sample_new_parent()).unwrap();

        let deleted = delete_parent(&conn, created.id).unwrap();

        assert!(deleted);
        assert!(get_parent_by_id(&conn, created.id).unwrap().is_none());
    }

    #[test]
    fn delete_parent_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!delete_parent(&conn, 999).unwrap());
    }

    #[test]
    fn delete_parent_cascades_to_parent_documents_and_child_parents() {
        let mut conn = setup_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("enable foreign key enforcement for this test connection");

        let parent = create_parent(&conn, &sample_new_parent()).unwrap();
        conn.execute(
            "INSERT INTO parent_documents (parent_id, document_type, file_path, created_at)
             VALUES (?1, 'ID_CARD', 'documents/parents/1/id.pdf', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            [parent.id],
        )
        .unwrap();

        let child_id: i64 = {
            crate::repositories::child_repository::insert_child(
                &mut conn,
                &crate::repositories::child_repository::NewChild {
                    first_name: "Alice".to_string(),
                    last_name: "Doe".to_string(),
                    date_of_birth: "2020-01-01".to_string(),
                    gender: crate::models::child::Gender::Female,
                    place_of_birth: None,
                    enrollment_date: "2026-01-01".to_string(),
                    group_name: None,
                    status: crate::models::child::ChildStatus::Active,
                    notes: None,
                    primary_phone: None,
                    allergies: None,
                    medical_notes: None,
                    class_id: None,
                },
            )
            .unwrap()
            .id
        };
        conn.execute(
            "INSERT INTO child_parents (child_id, parent_id, relation, created_at)
             VALUES (?1, ?2, 'Father', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            (child_id, parent.id),
        )
        .unwrap();

        assert!(delete_parent(&conn, parent.id).unwrap());

        let remaining_documents: i64 = conn
            .query_row("SELECT COUNT(*) FROM parent_documents WHERE parent_id = ?1", [parent.id], |row| {
                row.get(0)
            })
            .unwrap();
        let remaining_links: i64 = conn
            .query_row("SELECT COUNT(*) FROM child_parents WHERE parent_id = ?1", [parent.id], |row| row.get(0))
            .unwrap();

        assert_eq!(remaining_documents, 0, "ON DELETE CASCADE should remove parent_documents rows");
        assert_eq!(remaining_links, 0, "ON DELETE CASCADE should remove child_parents rows");
    }

    #[test]
    fn list_parents_paginates_correctly() {
        let conn = setup_db();
        for i in 0..5 {
            let mut input = sample_new_parent();
            input.last_name = format!("Doe{i}");
            create_parent(&conn, &input).unwrap();
        }

        let filter = ParentListFilter {
            search: None,
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 2,
            page_size: 2,
        };

        let (items, total) = list_parents(&conn, &filter).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].last_name, "Doe2");
    }

    #[test]
    fn list_parents_search_matches_first_or_last_name() {
        let conn = setup_db();
        let mut ali = sample_new_parent();
        ali.first_name = "Ali".to_string();
        ali.last_name = "Ben".to_string();
        create_parent(&conn, &ali).unwrap();
        create_parent(&conn, &sample_new_parent()).unwrap();

        let filter = ParentListFilter {
            search: Some("Ali Ben".to_string()),
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_parents(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].first_name, "Ali");
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("last_name"), Some("last_name"));
        assert_eq!(resolve_sort_column("id; DROP TABLE parents"), None);
    }
}
