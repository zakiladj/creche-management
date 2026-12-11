//! Repository layer for the Classes/Groups module (Phase 10.2),
//! mirroring `employee_repository.rs`'s exact shape: same `NewX`/
//! `UpdatedX`/`XListFilter` naming, same `SELECT_COLUMNS`/row-mapper
//! pattern, same sort-column whitelist convention (rule 40). Statistics
//! (`children_count`/`available_places`) are **not** computed here —
//! this file only ever returns plain `Class` rows; wrapping them into
//! `ClassWithStats` is `class_service.rs`'s job (rule 35: repositories
//! stay SQL-only).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::class::Class;

/// Columns allowed in `ORDER BY` — same whitelist pattern as
/// `employee_repository::ALLOWED_SORT_COLUMNS`. Nothing outside this
/// list is ever interpolated into SQL.
const ALLOWED_SORT_COLUMNS: &[&str] = &["name", "level", "capacity", "school_year", "created_at"];

const SELECT_COLUMNS: &str =
    "id, teacher_id, name, level, capacity, description, school_year, created_by, updated_by, created_at, updated_at";

/// Already-validated data ready to be inserted. Built by the service
/// layer. `created_by`/`updated_by` are deliberately absent — there is
/// no user/auth system yet to supply them (see `models::class::Class`'s
/// own doc comment); they are always written as `NULL` by
/// `create_class`/`update_class` below, never invented.
pub(crate) struct NewClass {
    pub teacher_id: i64,
    pub name: String,
    pub level: String,
    pub capacity: i64,
    pub description: Option<String>,
    pub school_year: String,
}

/// Already-validated data ready to overwrite a class's editable fields.
/// Same shape as `NewClass`.
pub(crate) struct UpdatedClass {
    pub teacher_id: i64,
    pub name: String,
    pub level: String,
    pub capacity: i64,
    pub description: Option<String>,
    pub school_year: String,
}

/// Already-validated listing parameters, matching
/// `employee_repository::EmployeeListFilter`'s shape. `sort_column`/
/// `sort_direction` are guaranteed (by construction, via
/// `resolve_sort_column`/`child_repository::resolve_sort_direction`) to
/// be one of the static whitelisted strings — never raw frontend input.
pub(crate) struct ClassListFilter {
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

fn map_row_to_class(row: &Row) -> rusqlite::Result<Class> {
    Ok(Class {
        id: row.get(0)?,
        teacher_id: row.get(1)?,
        name: row.get(2)?,
        level: row.get(3)?,
        capacity: row.get(4)?,
        description: row.get(5)?,
        school_year: row.get(6)?,
        created_by: row.get(7)?,
        updated_by: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

/// Escapes `%`, `_` and the escape character itself so a search term is
/// matched literally rather than as a `LIKE` pattern. Duplicated from
/// `employee_repository::escape_like` (private there) rather than
/// shared — same documented tradeoff already made repeatedly in this
/// project.
fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Inserts a new class. `created_at`/`updated_at` are set to the
/// current UTC time via SQLite's own `strftime`, the same convention as
/// `employee_repository::create_employee`. `created_by`/`updated_by`
/// are written as `NULL` — see `NewClass`'s own doc comment.
pub(crate) fn create_class(conn: &Connection, data: &NewClass) -> rusqlite::Result<Class> {
    conn.execute(
        "INSERT INTO classes (
            teacher_id, name, level, capacity, description, school_year,
            created_by, updated_by, created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            &data.teacher_id,
            &data.name,
            &data.level,
            &data.capacity,
            &data.description,
            &data.school_year,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM classes WHERE id = ?1"),
        [id],
        map_row_to_class,
    )
}

/// Fetches a single class by id, or `Ok(None)` if it does not exist.
pub(crate) fn get_class_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Class>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM classes WHERE id = ?1"),
        [id],
        map_row_to_class,
    )
    .optional()
}

/// Overwrites a class's editable fields and bumps `updated_at`. Returns
/// `Ok(None)` (without writing anything) if `id` does not exist — this
/// never creates a new row. `updated_by` stays `NULL` — see
/// `UpdatedClass`'s own doc comment.
pub(crate) fn update_class(conn: &Connection, id: i64, data: &UpdatedClass) -> rusqlite::Result<Option<Class>> {
    let affected = conn.execute(
        "UPDATE classes SET
            teacher_id = ?1,
            name = ?2,
            level = ?3,
            capacity = ?4,
            description = ?5,
            school_year = ?6,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?7",
        (
            &data.teacher_id,
            &data.name,
            &data.level,
            &data.capacity,
            &data.description,
            &data.school_year,
            id,
        ),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_class_by_id(conn, id)
}

/// Hard-deletes a class. `classes` has no status/lifecycle column (the
/// same deliberate schema decision already made for `parents`/
/// `employees`), so there is no "archived" state to move into. No other
/// table currently references `classes.id` (no child assignment exists
/// yet in this phase), so this delete has no cascade implications to
/// reason about at all — same "zero cascade risk" shape as
/// `delete_employee`.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if `id` did not
/// exist.
pub(crate) fn delete_class(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM classes WHERE id = ?1", [id])?;
    Ok(affected > 0)
}

/// Total number of rows in `classes`, with no filter at all. `classes`
/// has no archived/status column (see `delete_class`'s own doc comment
/// above — a class is hard-deleted, never archived), so this plain
/// `COUNT(*)` is already the complete, correct "how many groups exist"
/// answer with no lifecycle filter to apply. Used by the Dashboard's
/// "Groupes" stat card (`child_service::get_dashboard_stats`) — kept
/// separate from `list_classes`'s own filtered/paginated count rather
/// than reusing it, since that query always carries pagination/search
/// overhead this simple total never needs.
pub(crate) fn count_classes(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM classes", [], |row| row.get(0))
}

/// Returns one page of classes matching `filter`, plus the total number
/// of matching rows (before pagination) — same shape as
/// `employee_repository::list_employees`.
pub(crate) fn list_classes(conn: &Connection, filter: &ClassListFilter) -> rusqlite::Result<(Vec<Class>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(search) = &filter.search {
        let pattern = format!("%{}%", escape_like(search));
        conditions.push("(name LIKE ?? ESCAPE '\\' OR level LIKE ?? ESCAPE '\\')".replace("??", "?"));
        for _ in 0..2 {
            params.push(Box::new(pattern.clone()));
        }
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) FROM classes {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {SELECT_COLUMNS} FROM classes {where_clause} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_class,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::employee_repository::{self, NewEmployee};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn insert_test_teacher(conn: &Connection, phone: &str) -> i64 {
        employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Ben".to_string(),
                phone: phone.to_string(),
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
        .id
    }

    fn sample_new_class(teacher_id: i64) -> NewClass {
        NewClass {
            teacher_id,
            name: "TAHDIRI 1".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 20,
            description: None,
            school_year: "2026-2027".to_string(),
        }
    }

    #[test]
    fn create_class_inserts_and_returns_the_row() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");

        let class = create_class(&conn, &sample_new_class(teacher_id)).unwrap();

        assert_eq!(class.teacher_id, teacher_id);
        assert_eq!(class.name, "TAHDIRI 1");
        assert_eq!(class.level, "TAHDIRI");
        assert_eq!(class.capacity, 20);
        assert_eq!(class.school_year, "2026-2027");
        assert_eq!(class.created_by, None);
        assert_eq!(class.updated_by, None);
        assert!(!class.created_at.is_empty());
        assert_eq!(class.created_at, class.updated_at);
    }

    #[test]
    fn create_class_stores_description() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let mut input = sample_new_class(teacher_id);
        input.description = Some("Classe pour les tout-petits".to_string());

        let class = create_class(&conn, &input).unwrap();

        assert_eq!(class.description.as_deref(), Some("Classe pour les tout-petits"));
    }

    #[test]
    fn get_class_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_class_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_class_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let created = create_class(&conn, &sample_new_class(teacher_id)).unwrap();

        let fetched = get_class_by_id(&conn, created.id).unwrap().expect("class exists");

        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.name, "TAHDIRI 1");
    }

    #[test]
    fn update_class_overwrites_fields_and_preserves_created_at() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let other_teacher_id = insert_test_teacher(&conn, "0551111111");
        let created = create_class(&conn, &sample_new_class(teacher_id)).unwrap();

        let update = UpdatedClass {
            teacher_id: other_teacher_id,
            name: "TAHDIRI 2".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 25,
            description: Some("Nouvelle description".to_string()),
            school_year: "2027-2028".to_string(),
        };

        let updated = update_class(&conn, created.id, &update).unwrap().expect("class exists");

        assert_eq!(updated.teacher_id, other_teacher_id);
        assert_eq!(updated.name, "TAHDIRI 2");
        assert_eq!(updated.capacity, 25);
        assert_eq!(updated.school_year, "2027-2028");
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_class_returns_none_for_unknown_id() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let update = UpdatedClass {
            teacher_id,
            name: "TAHDIRI 1".to_string(),
            level: "TAHDIRI".to_string(),
            capacity: 20,
            description: None,
            school_year: "2026-2027".to_string(),
        };

        assert!(update_class(&conn, 999, &update).unwrap().is_none());
    }

    #[test]
    fn delete_class_removes_the_row() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let created = create_class(&conn, &sample_new_class(teacher_id)).unwrap();

        let deleted = delete_class(&conn, created.id).unwrap();

        assert!(deleted);
        assert!(get_class_by_id(&conn, created.id).unwrap().is_none());
    }

    #[test]
    fn delete_class_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!delete_class(&conn, 999).unwrap());
    }

    #[test]
    fn delete_class_never_deletes_the_teacher() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let created = create_class(&conn, &sample_new_class(teacher_id)).unwrap();

        delete_class(&conn, created.id).unwrap();

        assert!(employee_repository::get_employee_by_id(&conn, teacher_id).unwrap().is_some());
    }

    #[test]
    fn list_classes_paginates_correctly() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        for i in 0..5 {
            let mut input = sample_new_class(teacher_id);
            input.name = format!("TAHDIRI {i}");
            create_class(&conn, &input).unwrap();
        }

        let filter = ClassListFilter {
            search: None,
            sort_column: "name",
            sort_direction: "ASC",
            page: 2,
            page_size: 2,
        };

        let (items, total) = list_classes(&conn, &filter).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "TAHDIRI 2");
    }

    #[test]
    fn list_classes_search_matches_name_or_level() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        create_class(&conn, &sample_new_class(teacher_id)).unwrap();
        let mut other = sample_new_class(teacher_id);
        other.name = "Petits Loups".to_string();
        other.level = "Petite section".to_string();
        create_class(&conn, &other).unwrap();

        let filter = ClassListFilter {
            search: Some("Petite".to_string()),
            sort_column: "name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_classes(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].name, "Petits Loups");
    }

    #[test]
    fn count_classes_returns_zero_when_no_classes_exist() {
        let conn = setup_db();
        assert_eq!(count_classes(&conn).unwrap(), 0);
    }

    #[test]
    fn count_classes_returns_the_exact_number_of_rows() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        for i in 0..3 {
            let mut input = sample_new_class(teacher_id);
            input.name = format!("TAHDIRI {i}");
            create_class(&conn, &input).unwrap();
        }

        assert_eq!(count_classes(&conn).unwrap(), 3);
    }

    #[test]
    fn count_classes_decreases_after_a_delete() {
        let conn = setup_db();
        let teacher_id = insert_test_teacher(&conn, "0550000000");
        let first = create_class(&conn, &sample_new_class(teacher_id)).unwrap();
        create_class(&conn, &sample_new_class(teacher_id)).unwrap();
        assert_eq!(count_classes(&conn).unwrap(), 2);

        delete_class(&conn, first.id).unwrap();

        assert_eq!(count_classes(&conn).unwrap(), 1);
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("name"), Some("name"));
        assert_eq!(resolve_sort_column("id; DROP TABLE classes"), None);
    }
}
