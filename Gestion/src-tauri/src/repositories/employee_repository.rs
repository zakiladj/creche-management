//! Repository layer for the Employees module (Phase 10.1, extended in
//! Phase 10.1.1 with the profile/HR fields from migration 0006),
//! mirroring `parent_repository.rs`'s exact shape: same `NewX`/
//! `UpdatedX`/`XListFilter` naming, same `SELECT_COLUMNS`/row-mapper
//! pattern, same sort-column whitelist convention (rule 40). File
//! -backed fields (`photo_path`, `identity_document_*`, `diploma_*`)
//! follow `child_repository.rs`'s own split: never part of
//! `NewEmployee`/`UpdatedEmployee` (the general create/update path),
//! only ever set through their own dedicated setters
//! (`update_photo_path`/`update_identity_document`/`update_diploma_document`),
//! called by `employee_photo_service.rs`/`employee_document_service.rs`
//! after a file has actually been copied to disk — mirroring
//! `child_repository::update_photo_path`/`update_medical_certificate`
//! exactly.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::employee::{Employee, EmployeeStatus, EmployeeType};

/// Columns allowed in `ORDER BY` — same whitelist pattern as
/// `parent_repository::ALLOWED_SORT_COLUMNS`. Nothing outside this list
/// is ever interpolated into SQL.
const ALLOWED_SORT_COLUMNS: &[&str] = &["first_name", "last_name", "phone", "employee_type", "status", "created_at"];

const SELECT_COLUMNS: &str = "id, first_name, last_name, phone, secondary_phone, email, address, \
     employee_type, status, photo_path, barcode_code, salary, level, \
     identity_document_path, identity_document_name, diploma_path, diploma_name, \
     hire_date, created_at, updated_at";

/// Already-validated data ready to be inserted. Built by the service
/// layer. File-backed fields (`photo_path`, documents) are deliberately
/// absent — a brand-new employee cannot have a saved file yet; those
/// are attached in a second step, after creation, via
/// `employee_photo_service`/`employee_document_service`, exactly the
/// way `NewChild` also excludes `photo_path`/`medical_certificate_path`.
pub(crate) struct NewEmployee {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub employee_type: EmployeeType,
    pub status: EmployeeStatus,
    pub barcode_code: Option<String>,
    pub salary: Option<f64>,
    pub level: Option<String>,
    pub hire_date: Option<String>,
}

/// Already-validated data ready to overwrite an employee's editable
/// fields. Same file-backed-fields exclusion as `NewEmployee`.
pub(crate) struct UpdatedEmployee {
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub employee_type: EmployeeType,
    pub status: EmployeeStatus,
    pub barcode_code: Option<String>,
    pub salary: Option<f64>,
    pub level: Option<String>,
    pub hire_date: Option<String>,
}

/// Already-validated listing parameters, matching
/// `parent_repository::ParentListFilter`'s shape. `sort_column`/
/// `sort_direction` are guaranteed (by construction, via
/// `resolve_sort_column`/`child_repository::resolve_sort_direction`) to
/// be one of the static whitelisted strings — never raw frontend input.
/// `employee_type`/`status` are additional filters (beyond what
/// `ParentListFilter` needs), AND-combined when both are present — the
/// "teachers can be filtered easily" / "all active teachers" future
/// requirement a Class/Groups module will rely on
/// (`employee_type = TEACHER AND status = ACTIVE`).
pub(crate) struct EmployeeListFilter {
    pub search: Option<String>,
    pub employee_type: Option<EmployeeType>,
    pub status: Option<EmployeeStatus>,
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

fn map_row_to_employee(row: &Row) -> rusqlite::Result<Employee> {
    Ok(Employee {
        id: row.get(0)?,
        first_name: row.get(1)?,
        last_name: row.get(2)?,
        phone: row.get(3)?,
        secondary_phone: row.get(4)?,
        email: row.get(5)?,
        address: row.get(6)?,
        employee_type: row.get(7)?,
        status: row.get(8)?,
        photo_path: row.get(9)?,
        barcode_code: row.get(10)?,
        salary: row.get(11)?,
        level: row.get(12)?,
        identity_document_path: row.get(13)?,
        identity_document_name: row.get(14)?,
        diploma_path: row.get(15)?,
        diploma_name: row.get(16)?,
        hire_date: row.get(17)?,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
    })
}

/// Escapes `%`, `_` and the escape character itself so a search term is
/// matched literally rather than as a `LIKE` pattern. Duplicated from
/// `parent_repository::escape_like` (private there) rather than shared —
/// same documented tradeoff already made three times over in this
/// project (see `parent_document_service.rs`'s own note on this).
fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Inserts a new employee. `created_at`/`updated_at` are set to the
/// current UTC time via SQLite's own `strftime`, the same convention as
/// `parent_repository::create_parent`.
pub(crate) fn create_employee(conn: &Connection, data: &NewEmployee) -> rusqlite::Result<Employee> {
    conn.execute(
        "INSERT INTO employees (
            first_name, last_name, phone, secondary_phone, email, address,
            employee_type, status, barcode_code, salary, level, hire_date,
            created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            &data.first_name,
            &data.last_name,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.address,
            &data.employee_type,
            &data.status,
            &data.barcode_code,
            &data.salary,
            &data.level,
            &data.hire_date,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM employees WHERE id = ?1"),
        [id],
        map_row_to_employee,
    )
}

/// Fetches a single employee by id, or `Ok(None)` if it does not exist.
pub(crate) fn get_employee_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Employee>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM employees WHERE id = ?1"),
        [id],
        map_row_to_employee,
    )
    .optional()
}

/// Overwrites an employee's editable fields and bumps `updated_at`.
/// Returns `Ok(None)` (without writing anything) if `id` does not exist
/// — this never creates a new row. File-backed fields are untouched —
/// see `update_photo_path`/`update_identity_document`/
/// `update_diploma_document` below.
pub(crate) fn update_employee(
    conn: &Connection,
    id: i64,
    data: &UpdatedEmployee,
) -> rusqlite::Result<Option<Employee>> {
    let affected = conn.execute(
        "UPDATE employees SET
            first_name = ?1,
            last_name = ?2,
            phone = ?3,
            secondary_phone = ?4,
            email = ?5,
            address = ?6,
            employee_type = ?7,
            status = ?8,
            barcode_code = ?9,
            salary = ?10,
            level = ?11,
            hire_date = ?12,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?13",
        (
            &data.first_name,
            &data.last_name,
            &data.phone,
            &data.secondary_phone,
            &data.email,
            &data.address,
            &data.employee_type,
            &data.status,
            &data.barcode_code,
            &data.salary,
            &data.level,
            &data.hire_date,
            id,
        ),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_employee_by_id(conn, id)
}

/// Overwrites `photo_path` and bumps `updated_at`. Used only by
/// `employee_photo_service` after an image has been decoded, resized,
/// and saved to disk — mirrors `child_repository::update_photo_path`
/// exactly (absolute path, rule 33/57/67).
pub(crate) fn update_photo_path(conn: &Connection, id: i64, photo_path: &str) -> rusqlite::Result<Option<Employee>> {
    let affected = conn.execute(
        "UPDATE employees SET photo_path = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?2",
        (photo_path, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_employee_by_id(conn, id)
}

/// Overwrites `identity_document_path`/`identity_document_name` and
/// bumps `updated_at`. Used only by `employee_document_service` after a
/// PDF has been validated and copied to disk — mirrors
/// `child_repository::update_medical_certificate` exactly (relative
/// path, rule 68).
pub(crate) fn update_identity_document(
    conn: &Connection,
    id: i64,
    document_path: &str,
    document_name: &str,
) -> rusqlite::Result<Option<Employee>> {
    let affected = conn.execute(
        "UPDATE employees SET
            identity_document_path = ?1,
            identity_document_name = ?2,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?3",
        (document_path, document_name, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_employee_by_id(conn, id)
}

/// Overwrites `diploma_path`/`diploma_name` and bumps `updated_at` —
/// same shape as `update_identity_document`.
pub(crate) fn update_diploma_document(
    conn: &Connection,
    id: i64,
    document_path: &str,
    document_name: &str,
) -> rusqlite::Result<Option<Employee>> {
    let affected = conn.execute(
        "UPDATE employees SET
            diploma_path = ?1,
            diploma_name = ?2,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?3",
        (document_path, document_name, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_employee_by_id(conn, id)
}

/// Hard-deletes an employee. Still exists exactly as built in Phase
/// 10.1 — genuinely unchanged this phase — but is no longer the
/// intended way to "remove" an employee from daily use: `status =
/// INACTIVE` (via `update_employee`) is. No other table currently
/// references `employees.id`, so this delete still has no cascade
/// implications to reason about.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if `id` did not
/// exist.
pub(crate) fn delete_employee(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM employees WHERE id = ?1", [id])?;
    Ok(affected > 0)
}

/// Returns one page of employees matching `filter`, plus the total
/// number of matching rows (before pagination) — same shape as
/// `parent_repository::list_parents`, extended with `employee_type`/
/// `status` equality filters (AND-combined with the search condition
/// and with each other, when present).
pub(crate) fn list_employees(
    conn: &Connection,
    filter: &EmployeeListFilter,
) -> rusqlite::Result<(Vec<Employee>, i64)> {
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

    if let Some(employee_type) = filter.employee_type {
        conditions.push("employee_type = ?".to_string());
        params.push(Box::new(employee_type));
    }

    if let Some(status) = filter.status {
        conditions.push("status = ?".to_string());
        params.push(Box::new(status));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) FROM employees {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {SELECT_COLUMNS} FROM employees {where_clause} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_employee,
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

    fn sample_new_employee() -> NewEmployee {
        NewEmployee {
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
        }
    }

    #[test]
    fn create_employee_inserts_and_returns_the_row() {
        let conn = setup_db();

        let employee = create_employee(&conn, &sample_new_employee()).unwrap();

        assert_eq!(employee.first_name, "Sara");
        assert_eq!(employee.last_name, "Ben");
        assert_eq!(employee.phone, "0550000000");
        assert_eq!(employee.employee_type, EmployeeType::Teacher);
        assert_eq!(employee.status, EmployeeStatus::Active);
        assert_eq!(employee.photo_path, None);
        assert!(!employee.created_at.is_empty());
        assert_eq!(employee.created_at, employee.updated_at);
    }

    #[test]
    fn create_employee_stores_optional_fields() {
        let conn = setup_db();
        let mut input = sample_new_employee();
        input.email = Some("sara.ben@example.com".to_string());
        input.address = Some("12 Rue Example".to_string());
        input.secondary_phone = Some("0660000000".to_string());
        input.barcode_code = Some("BADGE-001".to_string());
        input.salary = Some(45000.5);
        input.level = Some("Senior".to_string());
        input.hire_date = Some("2024-09-01".to_string());
        input.status = EmployeeStatus::Inactive;

        let employee = create_employee(&conn, &input).unwrap();

        assert_eq!(employee.email.as_deref(), Some("sara.ben@example.com"));
        assert_eq!(employee.address.as_deref(), Some("12 Rue Example"));
        assert_eq!(employee.secondary_phone.as_deref(), Some("0660000000"));
        assert_eq!(employee.barcode_code.as_deref(), Some("BADGE-001"));
        assert_eq!(employee.salary, Some(45000.5));
        assert_eq!(employee.level.as_deref(), Some("Senior"));
        assert_eq!(employee.hire_date.as_deref(), Some("2024-09-01"));
        assert_eq!(employee.status, EmployeeStatus::Inactive);
    }

    #[test]
    fn get_employee_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_employee_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_employee_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let fetched = get_employee_by_id(&conn, created.id).unwrap().expect("employee exists");

        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.first_name, "Sara");
    }

    fn sample_update(base: &Employee) -> UpdatedEmployee {
        UpdatedEmployee {
            first_name: "Sarah".to_string(),
            last_name: base.last_name.clone(),
            phone: "0551111111".to_string(),
            secondary_phone: Some("0661111111".to_string()),
            email: Some("sarah.ben@example.com".to_string()),
            address: None,
            employee_type: EmployeeType::Director,
            status: EmployeeStatus::Inactive,
            barcode_code: Some("BADGE-002".to_string()),
            salary: Some(52000.0),
            level: Some("Lead".to_string()),
            hire_date: Some("2023-03-15".to_string()),
        }
    }

    #[test]
    fn update_employee_overwrites_fields_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let update = sample_update(&created);
        let updated = update_employee(&conn, created.id, &update).unwrap().expect("employee exists");

        assert_eq!(updated.first_name, "Sarah");
        assert_eq!(updated.phone, "0551111111");
        assert_eq!(updated.employee_type, EmployeeType::Director);
        assert_eq!(updated.status, EmployeeStatus::Inactive);
        assert_eq!(updated.barcode_code.as_deref(), Some("BADGE-002"));
        assert_eq!(updated.salary, Some(52000.0));
        assert_eq!(updated.level.as_deref(), Some("Lead"));
        assert_eq!(updated.hire_date.as_deref(), Some("2023-03-15"));
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_employee_returns_none_for_unknown_id() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();
        let update = sample_update(&created);

        assert!(update_employee(&conn, 999, &update).unwrap().is_none());
    }

    #[test]
    fn update_photo_path_sets_the_path_and_bumps_updated_at() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let updated = update_photo_path(&conn, created.id, "/media/employees/1/profile.jpg")
            .unwrap()
            .expect("employee exists");

        assert_eq!(updated.photo_path.as_deref(), Some("/media/employees/1/profile.jpg"));
    }

    #[test]
    fn update_photo_path_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(update_photo_path(&conn, 999, "/media/employees/999/profile.jpg").unwrap().is_none());
    }

    #[test]
    fn update_identity_document_sets_path_and_name() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let updated = update_identity_document(
            &conn,
            created.id,
            "documents/employees/1/identity-document.pdf",
            "carte-identite.pdf",
        )
        .unwrap()
        .expect("employee exists");

        assert_eq!(
            updated.identity_document_path.as_deref(),
            Some("documents/employees/1/identity-document.pdf")
        );
        assert_eq!(updated.identity_document_name.as_deref(), Some("carte-identite.pdf"));
    }

    #[test]
    fn update_diploma_document_sets_path_and_name() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let updated = update_diploma_document(&conn, created.id, "documents/employees/1/diploma.pdf", "diplome.pdf")
            .unwrap()
            .expect("employee exists");

        assert_eq!(updated.diploma_path.as_deref(), Some("documents/employees/1/diploma.pdf"));
        assert_eq!(updated.diploma_name.as_deref(), Some("diplome.pdf"));
    }

    #[test]
    fn delete_employee_removes_the_row() {
        let conn = setup_db();
        let created = create_employee(&conn, &sample_new_employee()).unwrap();

        let deleted = delete_employee(&conn, created.id).unwrap();

        assert!(deleted);
        assert!(get_employee_by_id(&conn, created.id).unwrap().is_none());
    }

    #[test]
    fn delete_employee_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!delete_employee(&conn, 999).unwrap());
    }

    #[test]
    fn list_employees_paginates_correctly() {
        let conn = setup_db();
        for i in 0..5 {
            let mut input = sample_new_employee();
            input.last_name = format!("Ben{i}");
            create_employee(&conn, &input).unwrap();
        }

        let filter = EmployeeListFilter {
            search: None,
            employee_type: None,
            status: None,
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 2,
            page_size: 2,
        };

        let (items, total) = list_employees(&conn, &filter).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].last_name, "Ben2");
    }

    #[test]
    fn list_employees_search_matches_first_or_last_name() {
        let conn = setup_db();
        let mut ali = sample_new_employee();
        ali.first_name = "Ali".to_string();
        ali.last_name = "Kadi".to_string();
        create_employee(&conn, &ali).unwrap();
        create_employee(&conn, &sample_new_employee()).unwrap();

        let filter = EmployeeListFilter {
            search: Some("Ali Kadi".to_string()),
            employee_type: None,
            status: None,
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_employees(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].first_name, "Ali");
    }

    #[test]
    fn list_employees_filters_by_employee_type() {
        let conn = setup_db();
        let mut teacher = sample_new_employee();
        teacher.employee_type = EmployeeType::Teacher;
        create_employee(&conn, &teacher).unwrap();

        let mut cleaner = sample_new_employee();
        cleaner.employee_type = EmployeeType::Cleaning;
        create_employee(&conn, &cleaner).unwrap();

        let filter = EmployeeListFilter {
            search: None,
            employee_type: Some(EmployeeType::Teacher),
            status: None,
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_employees(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].employee_type, EmployeeType::Teacher);
    }

    #[test]
    fn list_employees_filters_by_status() {
        let conn = setup_db();
        create_employee(&conn, &sample_new_employee()).unwrap(); // ACTIVE
        let mut inactive = sample_new_employee();
        inactive.status = EmployeeStatus::Inactive;
        create_employee(&conn, &inactive).unwrap();

        let filter = EmployeeListFilter {
            search: None,
            employee_type: None,
            status: Some(EmployeeStatus::Active),
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_employees(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].status, EmployeeStatus::Active);
    }

    #[test]
    fn list_employees_filters_active_teachers_together() {
        // The explicit future requirement this phase built for: "all
        // active teachers" (`employee_type = TEACHER AND status = ACTIVE`).
        let conn = setup_db();
        create_employee(&conn, &sample_new_employee()).unwrap(); // active teacher

        let mut inactive_teacher = sample_new_employee();
        inactive_teacher.status = EmployeeStatus::Inactive;
        create_employee(&conn, &inactive_teacher).unwrap();

        let mut active_cleaner = sample_new_employee();
        active_cleaner.employee_type = EmployeeType::Cleaning;
        create_employee(&conn, &active_cleaner).unwrap();

        let filter = EmployeeListFilter {
            search: None,
            employee_type: Some(EmployeeType::Teacher),
            status: Some(EmployeeStatus::Active),
            sort_column: "last_name",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_employees(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].employee_type, EmployeeType::Teacher);
        assert_eq!(items[0].status, EmployeeStatus::Active);
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("last_name"), Some("last_name"));
        assert_eq!(resolve_sort_column("id; DROP TABLE employees"), None);
    }
}
