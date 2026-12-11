//! Repository layer for the Attendance module (Phase 11) — daily
//! manual attendance per class, plus barcode-scanner attendance
//! reusing each child's existing `registration_number`. Mirrors
//! `financial_transaction_repository.rs`'s exact shape
//! (`SELECT_COLUMNS`/row-mapper, an `XListFilter` struct with a
//! sort-column whitelist, a read-projection struct for the list view).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::attendance::{AttendanceMethod, AttendanceRecord, AttendanceStatus, ChildAttendanceRow};

/// Columns allowed in `ORDER BY` for `list_attendance` — same
/// whitelist pattern as `financial_transaction_repository::ALLOWED_SORT_COLUMNS`,
/// pre-qualified with the `ar` table alias since the query joins
/// against `children`/`classes`.
const ALLOWED_SORT_COLUMNS: &[(&str, &str)] = &[
    ("date", "ar.date"),
    ("created_at", "ar.created_at"),
    ("status", "ar.status"),
];

/// `check_out_time` (Phase 11.1, migration 0013) is appended at the
/// end, not interleaved — same "append, don't interleave" convention
/// migration 0011 already established for `child_subscriptions`' own
/// trailing columns — so every existing positional `row.get(index)`
/// above it keeps working unchanged.
const SELECT_COLUMNS: &str = "id, child_id, class_id, date, status, method, check_in_time, notes, \
     created_by, updated_by, created_at, updated_at, check_out_time";

fn map_row_to_attendance_record(row: &Row) -> rusqlite::Result<AttendanceRecord> {
    Ok(AttendanceRecord {
        id: row.get(0)?,
        child_id: row.get(1)?,
        class_id: row.get(2)?,
        date: row.get(3)?,
        status: row.get(4)?,
        method: row.get(5)?,
        check_in_time: row.get(6)?,
        notes: row.get(7)?,
        created_by: row.get(8)?,
        updated_by: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
        check_out_time: row.get(12)?,
    })
}

fn map_row_to_child_attendance_row(row: &Row) -> rusqlite::Result<ChildAttendanceRow> {
    Ok(ChildAttendanceRow {
        id: row.get(0)?,
        child_id: row.get(1)?,
        child_first_name: row.get(2)?,
        child_last_name: row.get(3)?,
        registration_number: row.get(4)?,
        child_photo_path: row.get(5)?,
        class_id: row.get(6)?,
        class_name: row.get(7)?,
        date: row.get(8)?,
        status: row.get(9)?,
        method: row.get(10)?,
        check_in_time: row.get(11)?,
        notes: row.get(12)?,
        created_at: row.get(13)?,
        check_out_time: row.get(14)?,
    })
}

/// Resolves a frontend-supplied sort field name against the fixed
/// column whitelist, returning the already-qualified (`ar.`-prefixed)
/// column to interpolate into `ORDER BY`. `None` for anything not in
/// the list.
pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS
        .iter()
        .find(|(field, _)| *field == name)
        .map(|(_, column)| *column)
}

/// Already-validated data ready to be inserted. Built by the service
/// layer — `child_id`/`date`/`method`/`class_id` never change after
/// creation (no function here updates them); `status`/`check_in_time`/
/// `notes` are the only editable fields, via `update_attendance_record`
/// below. `created_by`/`updated_by` are deliberately absent — always
/// written as `NULL`, same convention as every other entity in this
/// project with no auth system yet.
pub(crate) struct NewAttendanceRecord {
    pub child_id: i64,
    pub class_id: Option<i64>,
    pub date: String,
    pub status: AttendanceStatus,
    pub method: AttendanceMethod,
    pub check_in_time: Option<String>,
    pub notes: Option<String>,
}

/// Already-validated data ready to overwrite an attendance record's
/// editable fields (status/check_in_time/notes only — see
/// `NewAttendanceRecord`'s own doc comment for why `child_id`/`date`/
/// `method` are immutable).
pub(crate) struct UpdatedAttendanceRecord {
    pub status: AttendanceStatus,
    pub check_in_time: Option<String>,
    pub notes: Option<String>,
}

/// Inserts a new attendance record. `created_at`/`updated_at` are set
/// to the current UTC time via SQLite's own `strftime`, the same
/// convention as every other repository's own insert function. The
/// caller is responsible for having already checked
/// `get_attendance_for_child_and_date` returns `None` — this function
/// does not re-check (the `UNIQUE(child_id, date)` index, migration
/// 0012, is the actual last-line-of-defense guarantee against a race).
pub(crate) fn create_attendance_record(
    conn: &Connection,
    data: &NewAttendanceRecord,
) -> rusqlite::Result<AttendanceRecord> {
    conn.execute(
        "INSERT INTO attendance_records (
            child_id, class_id, date, status, method, check_in_time, notes,
            created_by, updated_by, created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            &data.child_id,
            &data.class_id,
            &data.date,
            &data.status,
            &data.method,
            &data.check_in_time,
            &data.notes,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM attendance_records WHERE id = ?1"),
        [id],
        map_row_to_attendance_record,
    )
}

/// Overwrites an attendance record's editable fields and bumps
/// `updated_at`. Returns `Ok(None)` (without writing anything) if `id`
/// does not exist.
pub(crate) fn update_attendance_record(
    conn: &Connection,
    id: i64,
    data: &UpdatedAttendanceRecord,
) -> rusqlite::Result<Option<AttendanceRecord>> {
    let affected = conn.execute(
        "UPDATE attendance_records SET
            status = ?1,
            check_in_time = ?2,
            notes = ?3,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?4",
        (&data.status, &data.check_in_time, &data.notes, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_attendance_by_id(conn, id)
}

/// Sets `check_out_time` on an existing attendance record and bumps
/// `updated_at` (Phase 11.1) — a narrow, dedicated update, deliberately
/// separate from `update_attendance_record` above: a barcode checkout
/// must only ever touch `check_out_time`, never overwrite
/// `status`/`check_in_time`/`notes` along the way (those three would
/// all need to be re-supplied to call `update_attendance_record`
/// instead, risking an accidental overwrite). Returns `Ok(None)`
/// (without writing anything) if `id` does not exist.
pub(crate) fn record_check_out(conn: &Connection, id: i64, check_out_time: &str) -> rusqlite::Result<Option<AttendanceRecord>> {
    let affected = conn.execute(
        "UPDATE attendance_records SET
            check_out_time = ?1,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?2",
        (check_out_time, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_attendance_by_id(conn, id)
}

/// Fetches a single attendance record by id, or `Ok(None)` if it does
/// not exist.
pub(crate) fn get_attendance_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<AttendanceRecord>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM attendance_records WHERE id = ?1"),
        [id],
        map_row_to_attendance_record,
    )
    .optional()
}

/// The one query behind both "cannot create duplicate attendance for
/// the same child/date" (`create_attendance`) and the barcode scan's
/// own "has this child already been marked today?" check
/// (`scan_child_barcode`) — backed by the `UNIQUE(child_id, date)`
/// index (migration 0012), so this is a fast index lookup, not a scan.
pub(crate) fn get_attendance_for_child_and_date(
    conn: &Connection,
    child_id: i64,
    date: &str,
) -> rusqlite::Result<Option<AttendanceRecord>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM attendance_records WHERE child_id = ?1 AND date = ?2"),
        (child_id, date),
        map_row_to_attendance_record,
    )
    .optional()
}

/// Fetches one attendance record, enriched with its child's/class's
/// display names — the exact same shape `list_attendance` returns per
/// row, just scoped to a single known id. Used by `scan_child_barcode`
/// to build its confirmation payload (whether the record was just
/// created, or already existed from an earlier scan today), and by
/// `create_attendance`/`update_attendance` so every attendance command
/// returns this one consistent, display-ready shape.
pub(crate) fn get_attendance_row_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<ChildAttendanceRow>> {
    conn.query_row(
        &format!(
            "SELECT ar.id, ar.child_id, c.first_name, c.last_name, c.registration_number, \
             c.photo_path, ar.class_id, cls.name, ar.date, ar.status, ar.method, \
             ar.check_in_time, ar.notes, ar.created_at, ar.check_out_time \
             {LIST_BASE_QUERY} WHERE ar.id = ?1"
        ),
        [id],
        map_row_to_child_attendance_row,
    )
    .optional()
}

/// Already-validated listing parameters, matching
/// `FinancialTransactionListFilter`'s AND-combined-filters shape.
pub(crate) struct AttendanceListFilter {
    pub class_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<AttendanceStatus>,
    pub method: Option<AttendanceMethod>,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

const LIST_BASE_QUERY: &str = "
    FROM attendance_records ar
    JOIN children c ON c.id = ar.child_id
    LEFT JOIN classes cls ON cls.id = ar.class_id
";

/// Returns one page of *existing* attendance records matching
/// `filter`, plus the total number of matching rows (before
/// pagination) — same two-query shape as
/// `financial_transaction_repository::list_financial_transactions`.
/// Used both by the History page's own filters/pagination and by the
/// Manual Attendance page's "load today's already-marked records for
/// this class" fetch (`class_id` + `date_from == date_to ==` the
/// selected day). A child with no record for the requested range
/// simply does not appear — see `ChildAttendanceRow`'s own doc comment.
pub(crate) fn list_attendance(
    conn: &Connection,
    filter: &AttendanceListFilter,
) -> rusqlite::Result<(Vec<ChildAttendanceRow>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(class_id) = filter.class_id {
        conditions.push("ar.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(date_from) = &filter.date_from {
        conditions.push("ar.date >= ?".to_string());
        params.push(Box::new(date_from.clone()));
    }

    if let Some(date_to) = &filter.date_to {
        conditions.push("ar.date <= ?".to_string());
        params.push(Box::new(date_to.clone()));
    }

    if let Some(status) = filter.status {
        conditions.push("ar.status = ?".to_string());
        params.push(Box::new(status));
    }

    if let Some(method) = filter.method {
        conditions.push("ar.method = ?".to_string());
        params.push(Box::new(method));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) {LIST_BASE_QUERY} {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT ar.id, ar.child_id, c.first_name, c.last_name, c.registration_number, \
         c.photo_path, ar.class_id, cls.name, ar.date, ar.status, ar.method, \
         ar.check_in_time, ar.notes, ar.created_at, ar.check_out_time \
         {LIST_BASE_QUERY} {where_clause} ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_child_attendance_row,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

/// Every attendance record a child has ever had, most recent first.
/// Deliberately unpaginated, mirroring
/// `child_subscription_repository::list_child_subscriptions_by_child`'s
/// own reasoning — one child's own attendance history is bounded by
/// how many days this app has been in use for that one child, never
/// large enough within a single school year to need `LIMIT`/`OFFSET`.
pub(crate) fn list_attendance_history_for_child(conn: &Connection, child_id: i64) -> rusqlite::Result<Vec<AttendanceRecord>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM attendance_records WHERE child_id = ?1 ORDER BY date DESC, id DESC"
    ))?;

    let items = statement
        .query_map([child_id], map_row_to_attendance_record)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};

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

    fn create_test_class(conn: &Connection) -> i64 {
        let teacher_id = employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Benali".to_string(),
                phone: "0555000000".to_string(),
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
                name: "Petite Section".to_string(),
                level: "Petite section".to_string(),
                capacity: 20,
                description: None,
                school_year: "2026-2027".to_string(),
            },
        )
        .unwrap()
        .id
    }

    fn sample_record(child_id: i64, class_id: Option<i64>, date: &str) -> NewAttendanceRecord {
        NewAttendanceRecord {
            child_id,
            class_id,
            date: date.to_string(),
            status: AttendanceStatus::Present,
            method: AttendanceMethod::Manual,
            check_in_time: None,
            notes: None,
        }
    }

    #[test]
    fn create_attendance_record_inserts_and_returns_the_row() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let class_id = create_test_class(&conn);

        let record = create_attendance_record(&conn, &sample_record(child_id, Some(class_id), "2026-09-01")).unwrap();

        assert_eq!(record.child_id, child_id);
        assert_eq!(record.class_id, Some(class_id));
        assert_eq!(record.date, "2026-09-01");
        assert_eq!(record.status, AttendanceStatus::Present);
        assert_eq!(record.method, AttendanceMethod::Manual);
        assert_eq!(record.created_by, None);
    }

    #[test]
    fn get_attendance_for_child_and_date_finds_the_existing_record() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-01")).unwrap();

        let found = get_attendance_for_child_and_date(&conn, child_id, "2026-09-01").unwrap();
        assert!(found.is_some());

        let missing = get_attendance_for_child_and_date(&conn, child_id, "2026-09-02").unwrap();
        assert!(missing.is_none());
    }

    #[test]
    fn create_attendance_record_defaults_check_out_time_to_none() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");

        let record = create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-01")).unwrap();

        assert_eq!(record.check_out_time, None);
    }

    #[test]
    fn record_check_out_sets_check_out_time_and_preserves_other_fields() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let created = create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-01")).unwrap();

        let updated = record_check_out(&conn, created.id, "2026-09-01T16:05:00.000Z")
            .unwrap()
            .expect("record exists");

        assert_eq!(updated.check_out_time.as_deref(), Some("2026-09-01T16:05:00.000Z"));
        assert_eq!(updated.status, AttendanceStatus::Present);
        assert_eq!(updated.child_id, child_id);
        assert_eq!(updated.date, "2026-09-01");
    }

    #[test]
    fn record_check_out_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(record_check_out(&conn, 999, "2026-09-01T16:05:00.000Z").unwrap().is_none());
    }

    #[test]
    fn update_attendance_record_overwrites_status_and_preserves_child_and_date() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let created = create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-01")).unwrap();

        let updated = update_attendance_record(
            &conn,
            created.id,
            &UpdatedAttendanceRecord {
                status: AttendanceStatus::Late,
                check_in_time: Some("2026-09-01T08:05:00.000Z".to_string()),
                notes: Some("Retard bus".to_string()),
            },
        )
        .unwrap()
        .expect("record exists");

        assert_eq!(updated.status, AttendanceStatus::Late);
        assert_eq!(updated.check_in_time.as_deref(), Some("2026-09-01T08:05:00.000Z"));
        assert_eq!(updated.notes.as_deref(), Some("Retard bus"));
        assert_eq!(updated.child_id, child_id);
        assert_eq!(updated.date, "2026-09-01");
    }

    #[test]
    fn update_attendance_record_returns_none_for_unknown_id() {
        let conn = setup_db();
        let result = update_attendance_record(
            &conn,
            999,
            &UpdatedAttendanceRecord {
                status: AttendanceStatus::Present,
                check_in_time: None,
                notes: None,
            },
        )
        .unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn list_attendance_filters_by_class_and_date_and_resolves_names() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child_id = create_test_child(&mut conn, "Doe");
        create_attendance_record(&conn, &sample_record(child_id, Some(class_id), "2026-09-01")).unwrap();

        let other_child_id = create_test_child(&mut conn, "Kadi");
        create_attendance_record(&conn, &sample_record(other_child_id, Some(class_id), "2026-09-02")).unwrap();

        let filter = AttendanceListFilter {
            class_id: Some(class_id),
            date_from: Some("2026-09-01".to_string()),
            date_to: Some("2026-09-01".to_string()),
            status: None,
            method: None,
            sort_column: "ar.date",
            sort_direction: "DESC",
            page: 1,
            page_size: 25,
        };
        let (items, total) = list_attendance(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].child_last_name, "Doe");
        assert_eq!(items[0].class_name.as_deref(), Some("Petite Section"));
    }

    #[test]
    fn list_attendance_filters_by_status() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn, "Doe");
        let child_b = create_test_child(&mut conn, "Kadi");
        create_attendance_record(&conn, &sample_record(child_a, None, "2026-09-01")).unwrap();
        let mut absent = sample_record(child_b, None, "2026-09-01");
        absent.status = AttendanceStatus::Absent;
        create_attendance_record(&conn, &absent).unwrap();

        let filter = AttendanceListFilter {
            class_id: None,
            date_from: None,
            date_to: None,
            status: Some(AttendanceStatus::Absent),
            method: None,
            sort_column: "ar.date",
            sort_direction: "DESC",
            page: 1,
            page_size: 25,
        };
        let (items, total) = list_attendance(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].child_last_name, "Kadi");
    }

    #[test]
    fn list_attendance_history_for_child_orders_most_recent_first() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-01")).unwrap();
        create_attendance_record(&conn, &sample_record(child_id, None, "2026-09-05")).unwrap();

        let history = list_attendance_history_for_child(&conn, child_id).unwrap();

        assert_eq!(history.len(), 2);
        assert_eq!(history[0].date, "2026-09-05");
        assert_eq!(history[1].date, "2026-09-01");
    }

    #[test]
    fn list_attendance_history_for_child_is_empty_for_unknown_child() {
        let conn = setup_db();
        assert!(list_attendance_history_for_child(&conn, 999).unwrap().is_empty());
    }

    #[test]
    fn get_attendance_row_by_id_resolves_names_and_returns_none_for_unknown_id() {
        let mut conn = setup_db();
        let class_id = create_test_class(&conn);
        let child_id = create_test_child(&mut conn, "Doe");
        let created = create_attendance_record(&conn, &sample_record(child_id, Some(class_id), "2026-09-01")).unwrap();

        let row = get_attendance_row_by_id(&conn, created.id).unwrap().expect("row exists");
        assert_eq!(row.child_last_name, "Doe");
        assert_eq!(row.class_name.as_deref(), Some("Petite Section"));

        assert!(get_attendance_row_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("date"), Some("ar.date"));
        assert_eq!(resolve_sort_column("id; DROP TABLE attendance_records"), None);
    }
}
