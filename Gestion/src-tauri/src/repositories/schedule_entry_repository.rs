//! Repository layer for the Weekly Class Scheduling Foundation (Phase
//! 13.1) — the only place SQL for `schedule_entries` is written
//! (rule 35). Mirrors `attendance_repository.rs`'s exact shape
//! (`SELECT_COLUMNS` + row-mapper, `New*`/`Updated*` structs, a
//! `List*Filter` struct for the one list function).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::schedule_entry::{ScheduleEntry, ScheduleEntryRow};

const SELECT_COLUMNS: &str = "id, class_id, employee_id, activity_name, schedule_date, start_time, end_time, note, \
     created_by, updated_by, created_at, updated_at";

fn map_row_to_schedule_entry(row: &Row) -> rusqlite::Result<ScheduleEntry> {
    Ok(ScheduleEntry {
        id: row.get(0)?,
        class_id: row.get(1)?,
        employee_id: row.get(2)?,
        activity_name: row.get(3)?,
        schedule_date: row.get(4)?,
        start_time: row.get(5)?,
        end_time: row.get(6)?,
        note: row.get(7)?,
        created_by: row.get(8)?,
        updated_by: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn map_row_to_schedule_entry_row(row: &Row) -> rusqlite::Result<ScheduleEntryRow> {
    Ok(ScheduleEntryRow {
        id: row.get(0)?,
        class_id: row.get(1)?,
        class_name: row.get(2)?,
        employee_id: row.get(3)?,
        employee_first_name: row.get(4)?,
        employee_last_name: row.get(5)?,
        activity_name: row.get(6)?,
        schedule_date: row.get(7)?,
        start_time: row.get(8)?,
        end_time: row.get(9)?,
        note: row.get(10)?,
    })
}

/// Already-validated data for `create_schedule_entry`.
pub(crate) struct NewScheduleEntry {
    pub class_id: i64,
    pub employee_id: i64,
    pub activity_name: String,
    pub schedule_date: String,
    pub start_time: String,
    pub end_time: String,
    pub note: Option<String>,
}

/// Already-validated data for `update_schedule_entry` — every field is
/// editable (unlike, say, a child's `registration_number`): the Edit
/// form's own spec names Classe/Activité/Date/Heures/Responsable/Note
/// as all editable.
pub(crate) struct UpdatedScheduleEntry {
    pub class_id: i64,
    pub employee_id: i64,
    pub activity_name: String,
    pub schedule_date: String,
    pub start_time: String,
    pub end_time: String,
    pub note: Option<String>,
}

pub(crate) fn create_schedule_entry(conn: &Connection, data: &NewScheduleEntry) -> rusqlite::Result<ScheduleEntry> {
    conn.execute(
        "INSERT INTO schedule_entries (
            class_id, employee_id, activity_name, schedule_date, start_time, end_time, note,
            created_by, updated_by, created_at, updated_at
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         )",
        (&data.class_id, &data.employee_id, &data.activity_name, &data.schedule_date, &data.start_time, &data.end_time, &data.note),
    )?;

    let id = conn.last_insert_rowid();
    get_schedule_entry_by_id(conn, id).map(|entry| entry.expect("just-inserted schedule entry must exist"))
}

pub(crate) fn get_schedule_entry_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<ScheduleEntry>> {
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM schedule_entries WHERE id = ?1"), [id], map_row_to_schedule_entry).optional()
}

/// Overwrites a schedule entry's editable fields and bumps
/// `updated_at`. Returns `Ok(None)` (without writing anything) if `id`
/// does not exist.
pub(crate) fn update_schedule_entry(conn: &Connection, id: i64, data: &UpdatedScheduleEntry) -> rusqlite::Result<Option<ScheduleEntry>> {
    let affected = conn.execute(
        "UPDATE schedule_entries SET
            class_id = ?1,
            employee_id = ?2,
            activity_name = ?3,
            schedule_date = ?4,
            start_time = ?5,
            end_time = ?6,
            note = ?7,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?8",
        (&data.class_id, &data.employee_id, &data.activity_name, &data.schedule_date, &data.start_time, &data.end_time, &data.note, id),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_schedule_entry_by_id(conn, id)
}

/// Deletes exactly one schedule entry. Affects only this row — no
/// cascade to `classes`/`employees`/`children`, there is nothing to
/// cascade to (the FK direction only ever points *out* of this table).
pub(crate) fn delete_schedule_entry(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM schedule_entries WHERE id = ?1", [id])?;
    Ok(affected > 0)
}

/// Already-validated filters for `list_schedule_entries`. `date_from`/
/// `date_to` are both always supplied by the caller (the weekly view
/// always has a concrete selected week) — never optional, unlike most
/// other list filters in this project.
#[derive(Debug)]
pub(crate) struct ScheduleEntryListFilter {
    pub date_from: String,
    pub date_to: String,
    pub class_id: Option<i64>,
    pub employee_id: Option<i64>,
}

const LIST_BASE_QUERY: &str = "
    FROM schedule_entries se
    JOIN classes c ON c.id = se.class_id
    JOIN employees e ON e.id = se.employee_id
";

/// Every `schedule_entries` row in `[date_from, date_to]` matching the
/// optional class/employee filter, sorted `schedule_date ASC,
/// start_time ASC` (rule: the weekly view is date-centric, never
/// search-sorted). Deliberately **not paginated** — one selected
/// week's worth of entries for a single crèche is always a small,
/// bounded dataset; adding `LIMIT`/`OFFSET` here would be pagination
/// out of habit, not out of need (this phase's own explicit
/// instruction).
pub(crate) fn list_schedule_entries(conn: &Connection, filter: &ScheduleEntryListFilter) -> rusqlite::Result<Vec<ScheduleEntryRow>> {
    let mut conditions: Vec<String> = vec!["se.schedule_date >= ?".to_string(), "se.schedule_date <= ?".to_string()];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(filter.date_from.clone()), Box::new(filter.date_to.clone())];

    if let Some(class_id) = filter.class_id {
        conditions.push("se.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(employee_id) = filter.employee_id {
        conditions.push("se.employee_id = ?".to_string());
        params.push(Box::new(employee_id));
    }

    let sql = format!(
        "SELECT se.id, se.class_id, c.name, se.employee_id, e.first_name, e.last_name, \
             se.activity_name, se.schedule_date, se.start_time, se.end_time, se.note \
         {LIST_BASE_QUERY} WHERE {} \
         ORDER BY se.schedule_date ASC, se.start_time ASC",
        conditions.join(" AND ")
    );

    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_schedule_entry_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Finds every existing entry that would conflict with a candidate
/// `[start_time, end_time)` range on `schedule_date`, for either the
/// same `class_id` or the same `employee_id` — the standard
/// half-open-interval overlap test (`existing.start < new.end AND
/// existing.end > new.start`), which allows adjacent slots
/// (`09:00–10:00` followed by `10:00–11:00`) and rejects any real
/// overlap. `exclude_id` (the entry's own id, on an update) is never
/// compared against itself.
pub(crate) fn find_conflicting_entries(
    conn: &Connection,
    class_id: i64,
    employee_id: i64,
    schedule_date: &str,
    start_time: &str,
    end_time: &str,
    exclude_id: Option<i64>,
) -> rusqlite::Result<Vec<ScheduleEntry>> {
    let mut conditions = vec![
        "schedule_date = ?".to_string(),
        "start_time < ?".to_string(),
        "end_time > ?".to_string(),
        "(class_id = ? OR employee_id = ?)".to_string(),
    ];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![
        Box::new(schedule_date.to_string()),
        Box::new(end_time.to_string()),
        Box::new(start_time.to_string()),
        Box::new(class_id),
        Box::new(employee_id),
    ];

    if let Some(id) = exclude_id {
        conditions.push("id != ?".to_string());
        params.push(Box::new(id));
    }

    let sql = format!("SELECT {SELECT_COLUMNS} FROM schedule_entries WHERE {}", conditions.join(" AND "));

    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_schedule_entry)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_employee(conn: &Connection, last_name: &str, status: EmployeeStatus) -> i64 {
        let employee = employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: last_name.to_string(),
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
        .unwrap();

        if status == EmployeeStatus::Inactive {
            employee_repository::update_employee(
                conn,
                employee.id,
                &employee_repository::UpdatedEmployee {
                    first_name: employee.first_name.clone(),
                    last_name: employee.last_name.clone(),
                    phone: employee.phone.clone(),
                    secondary_phone: None,
                    email: None,
                    address: None,
                    employee_type: EmployeeType::Teacher,
                    status: EmployeeStatus::Inactive,
                    barcode_code: None,
                    salary: None,
                    level: None,
                    hire_date: None,
                },
            )
            .unwrap();
        }

        employee.id
    }

    fn create_test_class(conn: &Connection, teacher_id: i64) -> i64 {
        class_repository::create_class(
            conn,
            &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() },
        )
        .unwrap()
        .id
    }

    fn new_entry(class_id: i64, employee_id: i64, date: &str, start: &str, end: &str) -> NewScheduleEntry {
        NewScheduleEntry {
            class_id,
            employee_id,
            activity_name: "Dessin".to_string(),
            schedule_date: date.to_string(),
            start_time: start.to_string(),
            end_time: end.to_string(),
            note: None,
        }
    }

    #[test]
    fn create_and_get_schedule_entry_round_trips() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);

        let created = create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let fetched = get_schedule_entry_by_id(&conn, created.id).unwrap().unwrap();
        assert_eq!(fetched.activity_name, "Dessin");
        assert_eq!(fetched.start_time, "09:00");
        assert_eq!(fetched.end_time, "10:00");
        assert_eq!(fetched.created_at, fetched.updated_at);
    }

    #[test]
    fn update_schedule_entry_overwrites_fields_and_returns_none_when_missing() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        let created = create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let updated = update_schedule_entry(
            &conn,
            created.id,
            &UpdatedScheduleEntry {
                class_id,
                employee_id,
                activity_name: "Sport".to_string(),
                schedule_date: "2026-03-03".to_string(),
                start_time: "11:00".to_string(),
                end_time: "12:00".to_string(),
                note: Some("Tenue de sport".to_string()),
            },
        )
        .unwrap()
        .unwrap();

        assert_eq!(updated.activity_name, "Sport");
        assert_eq!(updated.schedule_date, "2026-03-03");
        assert_eq!(updated.note, Some("Tenue de sport".to_string()));

        let missing = update_schedule_entry(&conn, 999, &UpdatedScheduleEntry { class_id, employee_id, activity_name: "X".to_string(), schedule_date: "2026-03-03".to_string(), start_time: "11:00".to_string(), end_time: "12:00".to_string(), note: None }).unwrap();
        assert!(missing.is_none());
    }

    #[test]
    fn delete_schedule_entry_removes_only_the_selected_row() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        let first = create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();
        let second = create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "10:00", "11:00")).unwrap();

        let deleted = delete_schedule_entry(&conn, first.id).unwrap();
        assert!(deleted);
        assert!(get_schedule_entry_by_id(&conn, first.id).unwrap().is_none());
        assert!(get_schedule_entry_by_id(&conn, second.id).unwrap().is_some(), "deleting one entry must never remove another");

        let deleted_again = delete_schedule_entry(&conn, first.id).unwrap();
        assert!(!deleted_again);
    }

    /// `2026-03-01` is a Sunday and `2026-03-07` is the following
    /// Saturday — the Planning module's own canonical Sunday→Saturday
    /// week (`schedule-format.ts::weekRangeContaining`, no longer
    /// Monday→Sunday). The repository itself has no day-of-week
    /// concept — it filters whatever `[date_from, date_to]` range the
    /// frontend already resolved — so this test exercises the exact
    /// shape of range Planning now sends.
    #[test]
    fn list_schedule_entries_only_returns_the_selected_sunday_to_saturday_week() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-02-28", "09:00", "10:00")).unwrap(); // Saturday, the day before the selected week
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-01", "09:00", "10:00")).unwrap(); // Sunday, the first day of the selected week
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-08", "09:00", "10:00")).unwrap(); // next Sunday, the day after the selected week

        let items = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-01".to_string(), date_to: "2026-03-07".to_string(), class_id: None, employee_id: None }).unwrap();

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].schedule_date, "2026-03-01");
    }

    /// Both boundary days of a Sunday→Saturday week must be included
    /// — the range filter is inclusive on both ends.
    #[test]
    fn list_schedule_entries_includes_both_the_sunday_and_saturday_boundaries() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-01", "08:00", "09:00")).unwrap(); // Sunday — the week's first day
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-07", "08:00", "09:00")).unwrap(); // Saturday — the week's last day

        let items = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-01".to_string(), date_to: "2026-03-07".to_string(), class_id: None, employee_id: None }).unwrap();

        assert_eq!(items.len(), 2, "both the Sunday start and the Saturday end of the week must be included");
        assert!(items.iter().any(|item| item.schedule_date == "2026-03-01"));
        assert!(items.iter().any(|item| item.schedule_date == "2026-03-07"));
    }

    /// Simulates Planning's own Previous/Current/Next week navigation
    /// (`shiftWeek`, ±7 days) at the data layer: shifting the selected
    /// range by a week in either direction must land on exactly the
    /// adjacent Sunday→Saturday range, with no entry bleeding across
    /// the boundary.
    #[test]
    fn list_schedule_entries_previous_and_next_week_navigation_lands_on_adjacent_ranges() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-02-22", "09:00", "10:00")).unwrap(); // previous week (Sun 2026-02-22 -> Sat 2026-02-28)
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-01", "09:00", "10:00")).unwrap(); // current week (Sun 2026-03-01 -> Sat 2026-03-07)
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-08", "09:00", "10:00")).unwrap(); // next week (Sun 2026-03-08 -> Sat 2026-03-14)

        let previous = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-02-22".to_string(), date_to: "2026-02-28".to_string(), class_id: None, employee_id: None }).unwrap();
        assert_eq!(previous.len(), 1);
        assert_eq!(previous[0].schedule_date, "2026-02-22");

        let current = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-01".to_string(), date_to: "2026-03-07".to_string(), class_id: None, employee_id: None }).unwrap();
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].schedule_date, "2026-03-01");

        let next = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-08".to_string(), date_to: "2026-03-14".to_string(), class_id: None, employee_id: None }).unwrap();
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].schedule_date, "2026-03-08");
    }

    #[test]
    fn list_schedule_entries_filters_by_class_and_employee() {
        let conn = setup_db();
        let employee_a = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let employee_b = create_test_employee(&conn, "Kadi", EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_a);
        let class_b = create_test_class(&conn, employee_b);
        create_schedule_entry(&conn, &new_entry(class_a, employee_a, "2026-03-02", "09:00", "10:00")).unwrap();
        create_schedule_entry(&conn, &new_entry(class_b, employee_b, "2026-03-02", "09:00", "10:00")).unwrap();

        let by_class = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-02".to_string(), date_to: "2026-03-08".to_string(), class_id: Some(class_a), employee_id: None }).unwrap();
        assert_eq!(by_class.len(), 1);
        assert_eq!(by_class[0].class_id, class_a);

        let by_employee = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-02".to_string(), date_to: "2026-03-08".to_string(), class_id: None, employee_id: Some(employee_b) }).unwrap();
        assert_eq!(by_employee.len(), 1);
        assert_eq!(by_employee[0].employee_id, employee_b);
    }

    #[test]
    fn list_schedule_entries_sorts_by_date_then_start_time() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-03", "09:00", "10:00")).unwrap();
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "14:00", "15:00")).unwrap();
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let items = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-02".to_string(), date_to: "2026-03-08".to_string(), class_id: None, employee_id: None }).unwrap();

        assert_eq!(items.len(), 3);
        assert_eq!((items[0].schedule_date.as_str(), items[0].start_time.as_str()), ("2026-03-02", "09:00"));
        assert_eq!((items[1].schedule_date.as_str(), items[1].start_time.as_str()), ("2026-03-02", "14:00"));
        assert_eq!((items[2].schedule_date.as_str(), items[2].start_time.as_str()), ("2026-03-03", "09:00"));
    }

    #[test]
    fn empty_week_returns_an_empty_list() {
        let conn = setup_db();
        let items = list_schedule_entries(&conn, &ScheduleEntryListFilter { date_from: "2026-03-02".to_string(), date_to: "2026-03-08".to_string(), class_id: None, employee_id: None }).unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn find_conflicting_entries_detects_same_class_overlap() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:30")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_id, 999, "2026-03-02", "10:00", "11:00", None).unwrap();
        assert_eq!(conflicts.len(), 1, "09:00-10:30 overlaps 10:00-11:00");
    }

    #[test]
    fn find_conflicting_entries_detects_same_employee_overlap_across_different_classes() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let other_employee = create_test_employee(&conn, "Kadi", EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_id);
        let class_b = create_test_class(&conn, other_employee);
        create_schedule_entry(&conn, &new_entry(class_a, employee_id, "2026-03-02", "09:00", "10:30")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_b, employee_id, "2026-03-02", "10:00", "11:00", None).unwrap();
        assert_eq!(conflicts.len(), 1, "same employee, different class, overlapping time must still conflict");
    }

    #[test]
    fn find_conflicting_entries_allows_adjacent_slots() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_id, employee_id, "2026-03-02", "10:00", "11:00", None).unwrap();
        assert!(conflicts.is_empty(), "09:00-10:00 followed by 10:00-11:00 must be allowed (adjacent, not overlapping)");
    }

    #[test]
    fn find_conflicting_entries_allows_different_classes_and_employees_at_the_same_time() {
        let conn = setup_db();
        let employee_a = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let employee_b = create_test_employee(&conn, "Kadi", EmployeeStatus::Active);
        let class_a = create_test_class(&conn, employee_a);
        let class_b = create_test_class(&conn, employee_b);
        create_schedule_entry(&conn, &new_entry(class_a, employee_a, "2026-03-02", "09:00", "10:00")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_b, employee_b, "2026-03-02", "09:00", "10:00", None).unwrap();
        assert!(conflicts.is_empty(), "different class and different employee at the same time must be allowed");
    }

    #[test]
    fn find_conflicting_entries_excludes_the_entry_being_updated() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        let entry = create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_id, employee_id, "2026-03-02", "09:00", "10:00", Some(entry.id)).unwrap();
        assert!(conflicts.is_empty(), "an entry must never conflict with itself while being updated");
    }

    #[test]
    fn find_conflicting_entries_ignores_a_different_date() {
        let conn = setup_db();
        let employee_id = create_test_employee(&conn, "Doe", EmployeeStatus::Active);
        let class_id = create_test_class(&conn, employee_id);
        create_schedule_entry(&conn, &new_entry(class_id, employee_id, "2026-03-02", "09:00", "10:00")).unwrap();

        let conflicts = find_conflicting_entries(&conn, class_id, employee_id, "2026-03-03", "09:00", "10:00", None).unwrap();
        assert!(conflicts.is_empty());
    }
}
