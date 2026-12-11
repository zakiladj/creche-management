//! Repository for the executive Dashboard. Read-only: every function is a
//! `SELECT` aggregated in SQLite; nothing here writes. `today` is always
//! injected (an ISO `YYYY-MM-DD` local date resolved once by the service)
//! so each figure is deterministic and testable.

use rusqlite::Connection;

use crate::models::dashboard_overview::{
    AttendanceDay, EnrollmentTrendPoint, GroupShare, RecentRegistration, UpcomingBirthday,
};

/// The crèche's current local date, resolved once per command.
pub(crate) fn local_today(conn: &Connection) -> rusqlite::Result<String> {
    conn.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
}

// --- Children ---

pub(crate) struct ChildCounts {
    pub active: i64,
    pub total: i64,
    pub new_this_month: i64,
    pub new_previous_month: i64,
    pub unassigned_active: i64,
}

pub(crate) fn count_children(conn: &Connection, today: &str) -> rusqlite::Result<ChildCounts> {
    conn.query_row(
        "SELECT
            COALESCE(SUM(status = 'ACTIVE'), 0),
            COUNT(*),
            COALESCE(SUM(enrollment_date >= date(?1, 'start of month') AND enrollment_date < date(?1, 'start of month', '+1 month')), 0),
            COALESCE(SUM(enrollment_date >= date(?1, 'start of month', '-1 month') AND enrollment_date < date(?1, 'start of month')), 0),
            COALESCE(SUM(status = 'ACTIVE' AND class_id IS NULL), 0)
         FROM children",
        [today],
        |row| {
            Ok(ChildCounts {
                active: row.get(0)?,
                total: row.get(1)?,
                new_this_month: row.get(2)?,
                new_previous_month: row.get(3)?,
                unassigned_active: row.get(4)?,
            })
        },
    )
}

pub(crate) fn list_recent_registrations(conn: &Connection, limit: i64) -> rusqlite::Result<Vec<RecentRegistration>> {
    let mut statement = conn.prepare(
        "SELECT c.id, c.first_name, c.last_name, c.enrollment_date, c.registration_number, cls.name
         FROM children c
         LEFT JOIN classes cls ON cls.id = c.class_id
         WHERE c.status != 'ARCHIVED'
         ORDER BY c.enrollment_date DESC, c.id DESC
         LIMIT ?1",
    )?;
    let rows = statement.query_map([limit], |row| {
        Ok(RecentRegistration {
            child_id: row.get(0)?,
            first_name: row.get(1)?,
            last_name: row.get(2)?,
            enrollment_date: row.get(3)?,
            registration_number: row.get(4)?,
            group_name: row.get(5)?,
        })
    })?;
    rows.collect()
}

/// ACTIVE children whose next birthday falls within `within_days` of
/// `today` (inclusive), soonest first. A 29 February birthday resolves to
/// 1 March in a non-leap year (SQLite's own date arithmetic) and is
/// never dropped.
pub(crate) fn list_upcoming_birthdays(conn: &Connection, today: &str, within_days: i64, limit: i64) -> rusqlite::Result<Vec<UpcomingBirthday>> {
    let mut statement = conn.prepare(
        "SELECT id, first_name, last_name, next_birthday, turning_age, days_until FROM (
            SELECT id, first_name, last_name,
                   date(dob, '+' || ny || ' years') AS next_birthday,
                   ny AS turning_age,
                   CAST(julianday(date(dob, '+' || ny || ' years')) - julianday(?1) AS INTEGER) AS days_until
            FROM (
                SELECT id, first_name, last_name, dob, y,
                       CASE WHEN date(dob, '+' || y || ' years') >= ?1 THEN y ELSE y + 1 END AS ny
                FROM (
                    SELECT id, first_name, last_name, date_of_birth AS dob,
                           CAST(strftime('%Y', ?1) AS INTEGER) - CAST(strftime('%Y', date_of_birth) AS INTEGER) AS y
                    FROM children
                    WHERE status = 'ACTIVE'
                )
            )
         )
         WHERE turning_age > 0 AND days_until <= ?2
         ORDER BY next_birthday ASC, last_name ASC, first_name ASC, id ASC
         LIMIT ?3",
    )?;
    let rows = statement.query_map((today, within_days, limit), |row| {
        Ok(UpcomingBirthday {
            child_id: row.get(0)?,
            first_name: row.get(1)?,
            last_name: row.get(2)?,
            next_birthday: row.get(3)?,
            turning_age: row.get(4)?,
            days_until: row.get(5)?,
        })
    })?;
    rows.collect()
}

/// New registrations per calendar month for the `months` months ending
/// with `today`'s month, every month present (zero-filled), oldest first.
pub(crate) fn enrollment_trend(conn: &Connection, today: &str, months: i64) -> rusqlite::Result<Vec<EnrollmentTrendPoint>> {
    let mut statement = conn.prepare(
        "WITH RECURSIVE m(month_start, n) AS (
            SELECT date(?1, 'start of month', '-' || (?2 - 1) || ' months'), 1
            UNION ALL
            SELECT date(month_start, '+1 month'), n + 1 FROM m WHERE n < ?2
         )
         SELECT strftime('%Y-%m', month_start),
                (SELECT COUNT(*) FROM children c
                 WHERE c.enrollment_date >= month_start AND c.enrollment_date < date(month_start, '+1 month')),
                month_start = date(?1, 'start of month')
         FROM m ORDER BY month_start",
    )?;
    let rows = statement.query_map((today, months), |row| {
        Ok(EnrollmentTrendPoint { month: row.get(0)?, new_registrations: row.get(1)?, is_current_month: row.get(2)? })
    })?;
    rows.collect()
}

// --- Attendance ---

pub(crate) struct TodayAttendanceCounts {
    pub present: i64,
    pub late: i64,
    pub absent: i64,
    pub excused: i64,
}

/// Attendance of ACTIVE children for one date, by status.
pub(crate) fn count_attendance_on(conn: &Connection, date: &str) -> rusqlite::Result<TodayAttendanceCounts> {
    conn.query_row(
        "SELECT
            COALESCE(SUM(a.status = 'PRESENT'), 0),
            COALESCE(SUM(a.status = 'LATE'), 0),
            COALESCE(SUM(a.status = 'ABSENT'), 0),
            COALESCE(SUM(a.status = 'EXCUSED'), 0)
         FROM attendance_records a
         JOIN children c ON c.id = a.child_id AND c.status = 'ACTIVE'
         WHERE a.date = ?1",
        [date],
        |row| Ok(TodayAttendanceCounts { present: row.get(0)?, late: row.get(1)?, absent: row.get(2)?, excused: row.get(3)? }),
    )
}

/// Monday → Sunday of the week containing `today` (Reports' convention),
/// one entry per day. `present` includes LATE (rule 96).
pub(crate) fn weekly_attendance(conn: &Connection, today: &str) -> rusqlite::Result<Vec<AttendanceDay>> {
    let mut statement = conn.prepare(
        "WITH RECURSIVE d(day, n) AS (
            SELECT date(?1, 'weekday 0', '-6 days'), 0
            UNION ALL
            SELECT date(day, '+1 day'), n + 1 FROM d WHERE n < 6
         )
         SELECT d.day,
                COALESCE(SUM(a.status IN ('PRESENT', 'LATE')), 0),
                COALESCE(SUM(a.status = 'ABSENT'), 0),
                COALESCE(SUM(a.status = 'EXCUSED'), 0),
                COUNT(a.id),
                EXISTS (
                    SELECT 1 FROM attendance_records o
                    WHERE o.date >= date(?1, '-28 days') AND o.date < ?1
                      AND strftime('%w', o.date) = strftime('%w', d.day)
                )
         FROM d
         LEFT JOIN (
            SELECT ar.id, ar.date, ar.status FROM attendance_records ar
            JOIN children c ON c.id = ar.child_id AND c.status = 'ACTIVE'
            WHERE ar.date >= date(?1, 'weekday 0', '-6 days') AND ar.date <= date(?1, 'weekday 0')
         ) a ON a.date = d.day
         GROUP BY d.day
         ORDER BY d.day",
    )?;
    let rows = statement.query_map([today], |row| {
        let date: String = row.get(0)?;
        let recorded: i64 = row.get(4)?;
        let history_open: bool = row.get(5)?;
        Ok(AttendanceDay {
            is_today: date == today,
            is_future: date.as_str() > today,
            date,
            present: row.get(1)?,
            absent: row.get(2)?,
            excused: row.get(3)?,
            recorded,
            typically_open: history_open || recorded > 0,
        })
    })?;
    rows.collect()
}

// --- Groups ---

pub(crate) fn list_group_shares(conn: &Connection) -> rusqlite::Result<Vec<GroupShare>> {
    let mut statement = conn.prepare(
        "SELECT cl.id, cl.name, cl.capacity,
                (SELECT COUNT(*) FROM children c WHERE c.class_id = cl.id AND c.status = 'ACTIVE')
         FROM classes cl
         ORDER BY cl.name COLLATE NOCASE ASC, cl.id ASC",
    )?;
    let rows = statement.query_map([], |row| {
        let capacity: i64 = row.get(2)?;
        let children_count: i64 = row.get(3)?;
        Ok(GroupShare { group_id: row.get(0)?, name: row.get(1)?, children_count, capacity, available_places: (capacity - children_count).max(0) })
    })?;
    rows.collect()
}

// --- Finance ---

/// Unpaid / partially paid, non-cancelled subscriptions: how many and the
/// total still owed.
pub(crate) fn pending_payments(conn: &Connection) -> rusqlite::Result<(i64, f64)> {
    conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(remaining_amount), 0)
         FROM child_subscriptions
         WHERE status = 'ACTIVE' AND payment_status IN ('UNPAID', 'PARTIAL')",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// First and last day of `today`'s month.
pub(crate) fn month_bounds(conn: &Connection, today: &str) -> rusqlite::Result<(String, String)> {
    conn.query_row(
        "SELECT date(?1, 'start of month'), date(?1, 'start of month', '+1 month', '-1 day')",
        [today],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// Whole days elapsed since an RFC3339 timestamp (negative never; clamped).
pub(crate) fn days_since(conn: &Connection, timestamp: &str) -> rusqlite::Result<Option<i64>> {
    let value: Option<i64> = conn.query_row("SELECT CAST(julianday('now') - julianday(?1) AS INTEGER)", [timestamp], |row| row.get(0))?;
    Ok(value.map(|days| days.max(0)))
}
