//! Repository layer for the In-App Notifications Foundation (Phase
//! 14.1) — the only place SQL for `notifications` is written (rule
//! 35), mirroring `schedule_entry_repository.rs`'s exact shape
//! (`SELECT_COLUMNS` + row-mapper, a `New*` struct, a `List*Filter`
//! struct for the one list function).
//!
//! **Generator queries read `children`/`child_subscriptions` directly**
//! (`find_subscriptions_expiring_soon`/`find_subscriptions_expired`/
//! `find_subscriptions_with_outstanding_payment`) — the same
//! established "a repository may read another module's tables for its
//! own derived/read-only concern" precedent
//! `subscription_payment_report_repository.rs`/
//! `attendance_report_repository.rs` already set. These functions
//! never write to `children`/`child_subscriptions` — only to
//! `notifications`.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::attendance::AttendanceStatus;
use crate::models::notification::{Notification, NotificationEntityType, NotificationSeverity, NotificationType};

const SELECT_COLUMNS: &str = "id, notification_type, severity, title, message, entity_type, entity_id, unique_key, \
     is_read, created_at, read_at, dismissed_at";

fn map_row_to_notification(row: &Row) -> rusqlite::Result<Notification> {
    Ok(Notification {
        id: row.get(0)?,
        notification_type: row.get(1)?,
        severity: row.get(2)?,
        title: row.get(3)?,
        message: row.get(4)?,
        entity_type: row.get(5)?,
        entity_id: row.get(6)?,
        unique_key: row.get(7)?,
        is_read: row.get(8)?,
        created_at: row.get(9)?,
        read_at: row.get(10)?,
        dismissed_at: row.get(11)?,
    })
}

/// Already-validated data for `insert_notification_if_absent`.
pub(crate) struct NewNotification {
    pub notification_type: NotificationType,
    pub severity: NotificationSeverity,
    pub title: String,
    pub message: String,
    pub entity_type: Option<NotificationEntityType>,
    pub entity_id: Option<i64>,
    pub unique_key: String,
}

/// Inserts a new notification unless one with the same `unique_key`
/// already exists — `ON CONFLICT(unique_key) DO NOTHING` relies on
/// the `UNIQUE` index (migration 0015), a database-level guarantee
/// against duplicates, not an application-level "check then insert"
/// race. Returns whether a row was actually inserted (`false` means
/// this exact alert already existed — the idempotent, expected case
/// on every refresh after the first).
pub(crate) fn insert_notification_if_absent(conn: &Connection, data: &NewNotification) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "INSERT INTO notifications (
            notification_type, severity, title, message, entity_type, entity_id, unique_key,
            is_read, created_at, read_at, dismissed_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL, NULL)
         ON CONFLICT(unique_key) DO NOTHING",
        (&data.notification_type, &data.severity, &data.title, &data.message, &data.entity_type, &data.entity_id, &data.unique_key),
    )?;
    Ok(affected > 0)
}

pub(crate) fn get_notification_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Notification>> {
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM notifications WHERE id = ?1"), [id], map_row_to_notification).optional()
}

/// Marks one notification read. Idempotent: a second call on an
/// already-read notification leaves `read_at` unchanged (`COALESCE`)
/// and still reports success (`affected > 0`) — only a truly
/// nonexistent `id` returns `false`.
pub(crate) fn mark_notification_read(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE notifications SET is_read = 1, read_at = COALESCE(read_at, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) WHERE id = ?1",
        [id],
    )?;
    Ok(affected > 0)
}

/// Marks every currently-unread, non-dismissed notification as read.
/// Returns how many rows were actually changed.
pub(crate) fn mark_all_notifications_read(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE notifications SET is_read = 1, read_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE is_read = 0 AND dismissed_at IS NULL",
        [],
    )
}

/// Dismisses one notification — separate from read state (migration
/// 0015's own doc comment). Idempotent, same shape as
/// `mark_notification_read`.
pub(crate) fn dismiss_notification(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE notifications SET dismissed_at = COALESCE(dismissed_at, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) WHERE id = ?1",
        [id],
    )?;
    Ok(affected > 0)
}

/// Dismisses every notification in `ids` that isn't already dismissed
/// — used by the generator to retire alerts whose underlying
/// condition no longer holds (e.g. a subscription was renewed or
/// paid). Returns how many rows were actually changed.
pub(crate) fn dismiss_notifications_by_ids(conn: &Connection, ids: &[i64]) -> rusqlite::Result<usize> {
    if ids.is_empty() {
        return Ok(0);
    }

    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!("UPDATE notifications SET dismissed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE dismissed_at IS NULL AND id IN ({placeholders})");
    conn.execute(&sql, rusqlite::params_from_iter(ids.iter()))
}

/// `(notification_id, unique_key)` pairs for every non-dismissed
/// notification whose `unique_key` starts with `prefix` — used by the
/// generator to find alerts of one specific kind (e.g.
/// `"subscription_expiring:"`) still on file, so it can diff them
/// against the current candidate set and dismiss whichever no longer
/// apply. `unique_key LIKE ?` is a plain scan, not index-backed, but
/// `notifications` stays small for a single crèche's realistic data
/// volume (bounded further by the `notification_type` filter below),
/// the same scale reasoning this project's other generator-style
/// queries already document.
pub(crate) fn list_non_dismissed_unique_keys(conn: &Connection, notification_type: NotificationType, prefix: &str) -> rusqlite::Result<Vec<(i64, String)>> {
    let like_pattern = format!("{prefix}%");
    let mut statement = conn.prepare("SELECT id, unique_key FROM notifications WHERE notification_type = ?1 AND unique_key LIKE ?2 AND dismissed_at IS NULL")?;
    let rows = statement
        .query_map((&notification_type, &like_pattern), |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Already-validated filters for `list_notifications`.
#[derive(Debug, Default)]
pub(crate) struct NotificationListFilter {
    pub is_read: Option<bool>,
    pub severity: Option<NotificationSeverity>,
    pub notification_type: Option<NotificationType>,
    /// Dismissed notifications are excluded by default — a dismissed
    /// alert is retired history, not part of the active feed, but is
    /// never deleted (migration 0015's own doc comment).
    pub include_dismissed: bool,
    /// Notification types to exclude entirely (Phase 16.1's own
    /// permission-based content filtering — see
    /// `notification_service::excluded_notification_types_for`).
    /// Empty by default (via `#[derive(Default)]`'s empty `Vec`) —
    /// every pre-Phase-16.1 caller is unaffected.
    pub excluded_types: Vec<NotificationType>,
    pub page: u32,
    pub page_size: u32,
}

/// One page of notifications matching `filter`, newest first, plus
/// the total matching count — same two-query shape as every other
/// `list_*` function in this project.
pub(crate) fn list_notifications(conn: &Connection, filter: &NotificationListFilter) -> rusqlite::Result<(Vec<Notification>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if !filter.include_dismissed {
        conditions.push("dismissed_at IS NULL".to_string());
    }
    if let Some(is_read) = filter.is_read {
        conditions.push("is_read = ?".to_string());
        params.push(Box::new(is_read));
    }
    if let Some(severity) = filter.severity {
        conditions.push("severity = ?".to_string());
        params.push(Box::new(severity));
    }
    if let Some(notification_type) = filter.notification_type {
        conditions.push("notification_type = ?".to_string());
        params.push(Box::new(notification_type));
    }
    if !filter.excluded_types.is_empty() {
        let placeholders = filter.excluded_types.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        conditions.push(format!("notification_type NOT IN ({placeholders})"));
        for excluded_type in &filter.excluded_types {
            params.push(Box::new(*excluded_type));
        }
    }

    let where_sql = if conditions.is_empty() { String::new() } else { format!("WHERE {}", conditions.join(" AND ")) };

    let count_sql = format!("SELECT COUNT(*) FROM notifications {where_sql}");
    let total_items: i64 = conn.query_row(&count_sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| row.get(0))?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!("SELECT {SELECT_COLUMNS} FROM notifications {where_sql} ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?");
    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_notification)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

/// `COUNT`-only — the unread badge must never be derived from fetching
/// a full list (rule: dedicated `COUNT` query for the unread count).
pub(crate) fn count_unread_notifications(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM notifications WHERE is_read = 0 AND dismissed_at IS NULL", [], |row| row.get(0))
}

/// Same as `count_unread_notifications`, additionally excluding any
/// `notification_type` in `excluded_types` (Phase 16.1's permission
/// -based content filtering) — kept as a separate function rather than
/// adding a parameter to the one above, so every pre-existing call
/// site/test is completely untouched.
pub(crate) fn count_unread_notifications_excluding(conn: &Connection, excluded_types: &[NotificationType]) -> rusqlite::Result<i64> {
    if excluded_types.is_empty() {
        return count_unread_notifications(conn);
    }
    let placeholders = excluded_types.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!("SELECT COUNT(*) FROM notifications WHERE is_read = 0 AND dismissed_at IS NULL AND notification_type NOT IN ({placeholders})");
    conn.query_row(&sql, rusqlite::params_from_iter(excluded_types.iter()), |row| row.get(0))
}

// --- Generator candidate queries (read `children`/`child_subscriptions` only) ---

/// One child's current subscription, as far as the notification
/// generator is concerned — never a dedicated table, a read-only
/// projection (the same "no dedicated table" precedent every other
/// report/read-model in this project already uses).
#[derive(Debug, Clone)]
pub(crate) struct SubscriptionAlertCandidate {
    pub child_subscription_id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub end_date: String,
    pub remaining_amount: Option<f64>,
}

/// Every `ACTIVE` child's **current** subscription (the same "most
/// recently started" resolution `child_subscription_repository::get_current_child_subscription`
/// already uses, batched here via a correlated subquery instead of
/// one call per child — the same technique
/// `attendance_report_repository.rs`'s own `DAY_TYPE_SUBQUERY` already
/// established for "resolve per-row over many rows without an IPC
/// round trip per row"). Shared by all three candidate queries below.
const CURRENT_SUBSCRIPTION_BASE_QUERY: &str = "
    FROM child_subscriptions cs
    JOIN children c ON c.id = cs.child_id
    WHERE c.status = 'ACTIVE'
      AND cs.status = 'ACTIVE'
      AND cs.id = (
          SELECT cs2.id FROM child_subscriptions cs2
          WHERE cs2.child_id = cs.child_id
          ORDER BY cs2.start_date DESC, cs2.id DESC
          LIMIT 1
      )
";

fn map_row_to_subscription_alert_candidate(row: &Row) -> rusqlite::Result<SubscriptionAlertCandidate> {
    Ok(SubscriptionAlertCandidate {
        child_subscription_id: row.get(0)?,
        child_id: row.get(1)?,
        child_first_name: row.get(2)?,
        child_last_name: row.get(3)?,
        end_date: row.get(4)?,
        remaining_amount: row.get(5)?,
    })
}

/// Every child whose **current** subscription is `ACTIVE` and expires
/// within `near_expiry_days` from today (inclusive), but has not yet
/// expired — the exact same window shape
/// `child_subscription_repository::SubscriptionOverviewStatusFilter::ExpiringSoon`
/// already uses (`date('now')` to `date('now', '+N days')`), reusing
/// the project's one canonical near-expiry constant rather than a new
/// formula (see `notification_service::NEAR_EXPIRY_DAYS`).
pub(crate) fn find_subscriptions_expiring_soon(conn: &Connection, near_expiry_days: i64) -> rusqlite::Result<Vec<SubscriptionAlertCandidate>> {
    let sql = format!(
        "SELECT cs.id, cs.child_id, c.first_name, c.last_name, cs.end_date, cs.remaining_amount
         {CURRENT_SUBSCRIPTION_BASE_QUERY}
           AND date(cs.end_date) >= date('now')
           AND date(cs.end_date) <= date('now', '+{near_expiry_days} days')"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map([], map_row_to_subscription_alert_candidate)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Every child whose **current** subscription is `ACTIVE` and has
/// already expired (`end_date < today`) — "still relevant" is exactly
/// what the `ACTIVE` + "current subscription" scoping already
/// guarantees: an old, superseded subscription a child has since
/// renewed past is never the *current* one, so it can never appear
/// here, no matter how long ago it expired.
pub(crate) fn find_subscriptions_expired(conn: &Connection) -> rusqlite::Result<Vec<SubscriptionAlertCandidate>> {
    let sql = format!(
        "SELECT cs.id, cs.child_id, c.first_name, c.last_name, cs.end_date, cs.remaining_amount
         {CURRENT_SUBSCRIPTION_BASE_QUERY}
           AND date(cs.end_date) < date('now')"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map([], map_row_to_subscription_alert_candidate)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Every child whose **current** subscription is `ACTIVE` and has an
/// outstanding balance — reuses `child_subscriptions.payment_status`/
/// `remaining_amount` exactly as already computed and kept in sync by
/// `financial_transaction_repository::record_subscription_payment`
/// (Phase 10.7); never a second payment-status formula.
pub(crate) fn find_subscriptions_with_outstanding_payment(conn: &Connection) -> rusqlite::Result<Vec<SubscriptionAlertCandidate>> {
    let sql = format!(
        "SELECT cs.id, cs.child_id, c.first_name, c.last_name, cs.end_date, cs.remaining_amount
         {CURRENT_SUBSCRIPTION_BASE_QUERY}
           AND cs.payment_status IN ('UNPAID', 'PARTIAL')
           AND cs.remaining_amount > 0"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map([], map_row_to_subscription_alert_candidate)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

// --- Planning reminder candidate queries (Phase 14.2) — read `schedule_entries` only ---

/// Same join shape as `schedule_entry_repository::LIST_BASE_QUERY` —
/// duplicated rather than imported, since that `const` is private to
/// its own file (the same "duplicate across a protected file
/// boundary" convention this project uses everywhere else).
const PLANNING_BASE_QUERY: &str = "
    FROM schedule_entries se
    JOIN classes c ON c.id = se.class_id
    JOIN employees e ON e.id = se.employee_id
";

/// Same column list/order as `schedule_entry_repository::list_schedule_entries`'s
/// own `SELECT`, so `map_row_to_schedule_entry_row` below reads it
/// identically.
const PLANNING_SELECT_COLUMNS: &str = "se.id, se.class_id, c.name, se.employee_id, e.first_name, e.last_name, \
     se.activity_name, se.schedule_date, se.start_time, se.end_time, se.note";

fn map_row_to_schedule_entry_row(row: &Row) -> rusqlite::Result<crate::models::schedule_entry::ScheduleEntryRow> {
    Ok(crate::models::schedule_entry::ScheduleEntryRow {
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

/// Every `schedule_entries` row on exactly `date` (an ISO `YYYY-MM-DD`
/// string the caller already resolved as "today" or "tomorrow") — one
/// batched query, using the existing `idx_schedule_entries_date`
/// index (migration 0014), never one query per entry.
pub(crate) fn find_schedule_entries_on_date(conn: &Connection, date: &str) -> rusqlite::Result<Vec<crate::models::schedule_entry::ScheduleEntryRow>> {
    let sql = format!("SELECT {PLANNING_SELECT_COLUMNS} {PLANNING_BASE_QUERY} WHERE se.schedule_date = ?1 ORDER BY se.start_time ASC");
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map([date], map_row_to_schedule_entry_row)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Every `schedule_entries` row on `today` whose `start_time` (zero
/// -padded `HH:MM`, converted to minutes-since-midnight entirely in
/// SQL — never compared as a localized string) falls in
/// `[current_local_minutes, current_local_minutes + soon_threshold_minutes]`
/// — i.e. not yet started, and starting within the configured window.
/// Both bounds inclusive: an activity exactly `soon_threshold_minutes`
/// away still counts as "starting soon"; one already past its own
/// start time (negative remaining) never does. One batched query.
pub(crate) fn find_schedule_entries_starting_soon(
    conn: &Connection,
    today: &str,
    current_local_minutes: i64,
    soon_threshold_minutes: i64,
) -> rusqlite::Result<Vec<crate::models::schedule_entry::ScheduleEntryRow>> {
    let upper_bound_minutes = current_local_minutes + soon_threshold_minutes;
    let sql = format!(
        "SELECT {PLANNING_SELECT_COLUMNS} {PLANNING_BASE_QUERY}
         WHERE se.schedule_date = ?1
           AND (CAST(substr(se.start_time, 1, 2) AS INTEGER) * 60 + CAST(substr(se.start_time, 4, 2) AS INTEGER)) BETWEEN ?2 AND ?3
         ORDER BY se.start_time ASC"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement
        .query_map((today, current_local_minutes, upper_bound_minutes), map_row_to_schedule_entry_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

// --- Attendance anomaly candidate queries (Phase 15.2) — read `attendance_records`/`children` only ---

/// One `ACTIVE` child who has accumulated `occurrence_count` rows of a
/// given `AttendanceStatus` within a producer's own rolling window —
/// never a dedicated table, a read-only aggregation projection (the
/// same "no dedicated table" precedent every other report/read-model
/// in this project already uses).
#[derive(Debug, Clone)]
pub(crate) struct AttendanceAlertCandidate {
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub occurrence_count: i64,
}

fn map_row_to_attendance_alert_candidate(row: &Row) -> rusqlite::Result<AttendanceAlertCandidate> {
    Ok(AttendanceAlertCandidate {
        child_id: row.get(0)?,
        child_first_name: row.get(1)?,
        child_last_name: row.get(2)?,
        occurrence_count: row.get(3)?,
    })
}

/// Every currently-`ACTIVE` child with at least `threshold`
/// `attendance_records` rows of exactly `status`, dated within the
/// inclusive rolling window `[date('now', '-{lookback_days} days'),
/// date('now')]` — one batched `GROUP BY`/`HAVING` query (never one
/// query per child, never a full table fetch counted in Rust), reusing
/// the existing `idx_attendance_records_date` index (migration 0012)
/// for the date-range filter. Shared by all three attendance-anomaly
/// producers in `notification_service.rs`, which always pass their own
/// named threshold/lookback constants — never a raw number baked into
/// this SQL string. Same both-bounds-inclusive window convention
/// `NEAR_EXPIRY_DAYS`/`PLANNING_SOON_THRESHOLD_MINUTES` already
/// established elsewhere in this file, here applied going backward
/// (past) instead of forward (future): a 7-day lookback covers today
/// plus the 7 preceding calendar days (8 distinct days total), exactly
/// mirroring how `find_subscriptions_expiring_soon`'s 5-day window
/// covers today plus the 5 following days.
pub(crate) fn find_children_with_frequent_attendance_status(
    conn: &Connection,
    status: AttendanceStatus,
    lookback_days: i64,
    threshold: i64,
) -> rusqlite::Result<Vec<AttendanceAlertCandidate>> {
    let sql = format!(
        "SELECT ar.child_id, c.first_name, c.last_name, COUNT(*) AS occurrence_count
         FROM attendance_records ar
         JOIN children c ON c.id = ar.child_id
         WHERE ar.status = ?1
           AND c.status = 'ACTIVE'
           AND date(ar.date) >= date('now', '-{lookback_days} days')
           AND date(ar.date) <= date('now')
         GROUP BY ar.child_id, c.first_name, c.last_name
         HAVING COUNT(*) >= ?2
         ORDER BY ar.child_id"
    );
    let mut statement = conn.prepare(&sql)?;
    let items = statement.query_map((&status, threshold), map_row_to_attendance_alert_candidate)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::{ChildSubscriptionStatus, PaymentStatus};
    use crate::models::financial_transaction::PaymentMethod;
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::financial_transaction_repository::{self, RegisterSubscriptionPaymentInput};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn new_notification(unique_key: &str) -> NewNotification {
        NewNotification {
            notification_type: NotificationType::System,
            severity: NotificationSeverity::Info,
            title: "Titre".to_string(),
            message: "Message".to_string(),
            entity_type: None,
            entity_id: None,
            unique_key: unique_key.to_string(),
        }
    }

    #[test]
    fn insert_notification_if_absent_creates_a_new_row() {
        let conn = setup_db();

        let created = insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();

        assert!(created);
        let (items, total) = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(total, 1);
        assert_eq!(items[0].unique_key, "test:1");
        assert!(!items[0].is_read);
        assert!(items[0].dismissed_at.is_none());
    }

    #[test]
    fn insert_notification_if_absent_is_idempotent_on_the_same_unique_key() {
        let conn = setup_db();

        let first = insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        let second = insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();

        assert!(first);
        assert!(!second, "a second insert with the same unique_key must never create a duplicate row");
        let (_, total) = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(total, 1);
    }

    #[test]
    fn mark_notification_read_is_idempotent() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        let id = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0[0].id;

        assert!(mark_notification_read(&conn, id).unwrap());
        let first_read_at = get_notification_by_id(&conn, id).unwrap().unwrap().read_at;

        assert!(mark_notification_read(&conn, id).unwrap(), "marking an already-read notification read again must still succeed");
        let second_read_at = get_notification_by_id(&conn, id).unwrap().unwrap().read_at;
        assert_eq!(first_read_at, second_read_at, "read_at must never change once set");
    }

    #[test]
    fn mark_notification_read_returns_false_for_an_unknown_id() {
        let conn = setup_db();
        assert!(!mark_notification_read(&conn, 999).unwrap());
    }

    #[test]
    fn mark_all_notifications_read_only_affects_unread_non_dismissed_rows() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:2")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:3")).unwrap();
        let ids: Vec<i64> = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0.iter().map(|n| n.id).collect();
        mark_notification_read(&conn, ids[0]).unwrap();
        dismiss_notification(&conn, ids[1]).unwrap();

        let affected = mark_all_notifications_read(&conn).unwrap();

        assert_eq!(affected, 1, "only the one still-unread, non-dismissed notification should be affected");
    }

    #[test]
    fn dismiss_notification_is_separate_from_read_state() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        let id = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0[0].id;

        assert!(dismiss_notification(&conn, id).unwrap());

        let notification = get_notification_by_id(&conn, id).unwrap().unwrap();
        assert!(notification.dismissed_at.is_some());
        assert!(!notification.is_read, "dismissing must never mark a notification read");
    }

    #[test]
    fn list_notifications_excludes_dismissed_by_default() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:2")).unwrap();
        // `list_notifications` sorts newest-first (`created_at DESC, id DESC`), so `ids[0]` is "test:2" (the higher id).
        let ids: Vec<i64> = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0.iter().map(|n| n.id).collect();
        dismiss_notification(&conn, ids[0]).unwrap();

        let (items, total) = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(total, 1);
        assert_eq!(items[0].unique_key, "test:1");

        let (_, total_with_dismissed) = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, include_dismissed: true, ..Default::default() }).unwrap();
        assert_eq!(total_with_dismissed, 2, "dismissed notifications are retired, never deleted");
    }

    #[test]
    fn list_notifications_filters_by_read_state() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:2")).unwrap();
        // `list_notifications` sorts newest-first (`created_at DESC, id DESC`), so `ids[0]` is "test:2" (the higher id).
        let ids: Vec<i64> = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0.iter().map(|n| n.id).collect();
        mark_notification_read(&conn, ids[0]).unwrap();

        let (unread, unread_total) = list_notifications(&conn, &NotificationListFilter { is_read: Some(false), page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(unread_total, 1);
        assert_eq!(unread[0].unique_key, "test:1");

        let (read, read_total) = list_notifications(&conn, &NotificationListFilter { is_read: Some(true), page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(read_total, 1);
        assert_eq!(read[0].unique_key, "test:2");
    }

    #[test]
    fn list_notifications_filters_by_severity_and_type() {
        let conn = setup_db();
        conn.execute(
            "INSERT INTO notifications (notification_type, severity, title, message, unique_key, is_read, created_at)
             VALUES ('SUBSCRIPTION', 'CRITICAL', 'T', 'M', 'a', 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO notifications (notification_type, severity, title, message, unique_key, is_read, created_at)
             VALUES ('PAYMENT', 'WARNING', 'T', 'M', 'b', 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            [],
        )
        .unwrap();

        let (by_severity, _) = list_notifications(&conn, &NotificationListFilter { severity: Some(NotificationSeverity::Critical), page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(by_severity.len(), 1);
        assert_eq!(by_severity[0].unique_key, "a");

        let (by_type, _) = list_notifications(&conn, &NotificationListFilter { notification_type: Some(NotificationType::Payment), page: 1, page_size: 25, ..Default::default() }).unwrap();
        assert_eq!(by_type.len(), 1);
        assert_eq!(by_type[0].unique_key, "b");
    }

    #[test]
    fn list_notifications_pagination_is_correct() {
        let conn = setup_db();
        for index in 0..5 {
            insert_notification_if_absent(&conn, &new_notification(&format!("test:{index}"))).unwrap();
        }

        let (items, total) = list_notifications(&conn, &NotificationListFilter { page: 2, page_size: 2, ..Default::default() }).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn list_notifications_empty_returns_safely() {
        let conn = setup_db();

        let (items, total) = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap();

        assert!(items.is_empty());
        assert_eq!(total, 0);
    }

    #[test]
    fn count_unread_notifications_excludes_read_and_dismissed() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &new_notification("test:1")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:2")).unwrap();
        insert_notification_if_absent(&conn, &new_notification("test:3")).unwrap();
        let ids: Vec<i64> = list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, ..Default::default() }).unwrap().0.iter().map(|n| n.id).collect();
        mark_notification_read(&conn, ids[0]).unwrap();
        dismiss_notification(&conn, ids[1]).unwrap();

        assert_eq!(count_unread_notifications(&conn).unwrap(), 1);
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

    fn create_test_plan(conn: &Connection, price: f64) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Test".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id
    }

    fn create_subscription(conn: &Connection, child_id: i64, plan_id: i64, start_date: &str, end_date: &str, amount_paid: Option<f64>) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription { child_id, subscription_id: plan_id, start_date: start_date.to_string(), end_date: end_date.to_string(), amount_paid, status: ChildSubscriptionStatus::Active },
        )
        .unwrap()
        .id
    }

    fn register_payment(conn: &mut Connection, child_subscription_id: i64, amount: f64, entry_date: &str) {
        let snapshot = financial_transaction_repository::get_subscription_payment_snapshot(conn, child_subscription_id).unwrap().unwrap();
        let already_paid = snapshot.paid_amount.unwrap_or(0.0);
        let final_amount = snapshot.final_amount.unwrap();
        let new_paid = already_paid + amount;
        let new_remaining = (final_amount - new_paid).max(0.0);
        let new_status = if new_remaining <= 0.0 { PaymentStatus::Paid } else { PaymentStatus::Partial };

        financial_transaction_repository::record_subscription_payment(
            conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id,
                amount,
                entry_date: entry_date.to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: new_paid,
                new_remaining_amount: new_remaining,
                new_payment_status: new_status,
            },
        )
        .unwrap();
    }

    /// Dates are derived from SQLite's own `date('now', ...)` inside
    /// the test itself — the same project convention `CLAUDE.md` rule
    /// 93 established — since the near-expiry window this function
    /// implements is itself computed against `date('now')`.
    #[test]
    fn find_subscriptions_expiring_soon_matches_the_near_expiry_window() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);

        let soon_end_date: String = conn.query_row("SELECT date('now', '+3 days')", [], |row| row.get(0)).unwrap();
        let soon_child = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, soon_child, plan_id, "2026-01-01", &soon_end_date, Some(10000.0));

        let far_end_date: String = conn.query_row("SELECT date('now', '+30 days')", [], |row| row.get(0)).unwrap();
        let far_child = create_test_child(&mut conn, "Kadi");
        create_subscription(&conn, far_child, plan_id, "2026-01-01", &far_end_date, Some(10000.0));

        let candidates = find_subscriptions_expiring_soon(&conn, 5).unwrap();

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].child_id, soon_child);
    }

    #[test]
    fn find_subscriptions_expired_only_matches_the_current_subscription() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe");
        // An old, superseded subscription that expired long ago.
        create_subscription(&conn, child_id, plan_id, "2000-01-01", "2000-01-31", Some(10000.0));
        // The child's current subscription, also already expired.
        let past_end_date: String = conn.query_row("SELECT date('now', '-1 days')", [], |row| row.get(0)).unwrap();
        let current_id = create_subscription(&conn, child_id, plan_id, "2025-01-01", &past_end_date, Some(10000.0));

        let candidates = find_subscriptions_expired(&conn).unwrap();

        assert_eq!(candidates.len(), 1, "an old superseded subscription must never also generate its own expired alert");
        assert_eq!(candidates[0].child_subscription_id, current_id);
    }

    #[test]
    fn find_subscriptions_expired_excludes_unrelated_active_subscriptions() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe");
        let future_end_date: String = conn.query_row("SELECT date('now', '+60 days')", [], |row| row.get(0)).unwrap();
        create_subscription(&conn, child_id, plan_id, "2026-01-01", &future_end_date, Some(10000.0));

        let candidates = find_subscriptions_expired(&conn).unwrap();

        assert!(candidates.is_empty(), "a subscription that is not expired must never be flagged");
    }

    #[test]
    fn find_subscriptions_with_outstanding_payment_reuses_payment_status() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let unpaid_child = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, unpaid_child, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));

        let paid_child = create_test_child(&mut conn, "Kadi");
        let paid_sub = create_subscription(&conn, paid_child, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));
        register_payment(&mut conn, paid_sub, 10000.0, "2026-01-05");

        let candidates = find_subscriptions_with_outstanding_payment(&conn).unwrap();

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].child_id, unpaid_child);
    }

    #[test]
    fn list_non_dismissed_unique_keys_filters_by_prefix_and_type() {
        let conn = setup_db();
        insert_notification_if_absent(&conn, &NewNotification { unique_key: "subscription_expiring:1".to_string(), notification_type: NotificationType::Subscription, ..new_notification("x") }).unwrap();
        insert_notification_if_absent(&conn, &NewNotification { unique_key: "subscription_expired:2".to_string(), notification_type: NotificationType::Subscription, ..new_notification("x") }).unwrap();
        insert_notification_if_absent(&conn, &NewNotification { unique_key: "payment_overdue:1".to_string(), notification_type: NotificationType::Payment, ..new_notification("x") }).unwrap();

        let keys = list_non_dismissed_unique_keys(&conn, NotificationType::Subscription, "subscription_expiring:").unwrap();

        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].1, "subscription_expiring:1");
    }

    // --- Planning reminder candidate queries ---

    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
    use crate::repositories::schedule_entry_repository::{self, NewScheduleEntry};

    fn create_test_employee_for_planning(conn: &Connection, last_name: &str) -> i64 {
        employee_repository::create_employee(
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
        .unwrap()
        .id
    }

    fn create_test_class_for_planning(conn: &Connection, teacher_id: i64) -> i64 {
        class_repository::create_class(
            conn,
            &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() },
        )
        .unwrap()
        .id
    }

    fn create_test_schedule_entry(conn: &Connection, class_id: i64, employee_id: i64, date: &str, start: &str, end: &str) -> i64 {
        schedule_entry_repository::create_schedule_entry(
            conn,
            &NewScheduleEntry { class_id, employee_id, activity_name: "Dessin".to_string(), schedule_date: date.to_string(), start_time: start.to_string(), end_time: end.to_string(), note: None },
        )
        .unwrap()
        .id
    }

    #[test]
    fn find_schedule_entries_on_date_only_returns_the_exact_date() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "09:00", "10:00");
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-08", "09:00", "10:00");

        let items = find_schedule_entries_on_date(&conn, "2026-10-07").unwrap();

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].schedule_date, "2026-10-07");
    }

    #[test]
    fn find_schedule_entries_on_date_batches_multiple_entries_in_one_query() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "09:00", "10:00");
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "11:00", "12:00");
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "14:00", "15:00");

        let items = find_schedule_entries_on_date(&conn, "2026-10-07").unwrap();

        assert_eq!(items.len(), 3, "all three same-day entries must come back from the one batched query");
        assert_eq!(items[0].start_time, "09:00", "sorted by start_time ASC");
    }

    #[test]
    fn find_schedule_entries_starting_soon_includes_the_exact_threshold_boundary() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        // current time 09:30, threshold 30 minutes -> 10:00 is exactly at the boundary.
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "10:00", "11:00");

        let items = find_schedule_entries_starting_soon(&conn, "2026-10-07", 9 * 60 + 30, 30).unwrap();

        assert_eq!(items.len(), 1, "an activity exactly at the threshold boundary must be included");
    }

    #[test]
    fn find_schedule_entries_starting_soon_excludes_just_past_the_threshold() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        // current time 09:29, threshold 30 minutes -> 10:00 is 31 minutes away.
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "10:00", "11:00");

        let items = find_schedule_entries_starting_soon(&conn, "2026-10-07", 9 * 60 + 29, 30).unwrap();

        assert!(items.is_empty(), "an activity 31 minutes away must not be included under a 30-minute threshold");
    }

    #[test]
    fn find_schedule_entries_starting_soon_excludes_already_started_activities() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        // current time 10:05, activity started at 10:00 (5 minutes ago).
        create_test_schedule_entry(&conn, class_id, employee_id, "2026-10-07", "10:00", "11:00");

        let items = find_schedule_entries_starting_soon(&conn, "2026-10-07", 10 * 60 + 5, 30).unwrap();

        assert!(items.is_empty(), "an already-started activity must never be reported as 'starting soon'");
    }

    // --- Attendance anomaly candidate queries (Phase 15.2) ---

    use crate::models::attendance::AttendanceMethod;
    use crate::repositories::attendance_repository::{self, NewAttendanceRecord};

    fn create_test_attendance_record(conn: &Connection, child_id: i64, date: &str, status: AttendanceStatus) {
        attendance_repository::create_attendance_record(
            conn,
            &NewAttendanceRecord { child_id, class_id: None, date: date.to_string(), status, method: AttendanceMethod::Manual, check_in_time: None, notes: None },
        )
        .unwrap();
    }

    fn set_child_status(conn: &Connection, child_id: i64, status: ChildStatus) {
        conn.execute("UPDATE children SET status = ?1 WHERE id = ?2", (&status, child_id)).unwrap();
    }

    #[test]
    fn find_children_with_frequent_attendance_status_meets_threshold() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day_offset in 0..3 {
            let date: String = conn.query_row(&format!("SELECT date('now', '-{day_offset} days')"), [], |row| row.get(0)).unwrap();
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 3).unwrap();

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].child_id, child_id);
        assert_eq!(candidates[0].occurrence_count, 3);
    }

    #[test]
    fn find_children_with_frequent_attendance_status_excludes_below_threshold() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day_offset in 0..2 {
            let date: String = conn.query_row(&format!("SELECT date('now', '-{day_offset} days')"), [], |row| row.get(0)).unwrap();
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 3).unwrap();

        assert!(candidates.is_empty(), "only 2 absences must not meet a threshold of 3");
    }

    #[test]
    fn find_children_with_frequent_attendance_status_ignores_records_outside_the_lookback_window() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        // 2 recent absences (within the window) + 1 old absence (outside it) — must not reach the threshold of 3.
        for day_offset in 0..2 {
            let date: String = conn.query_row(&format!("SELECT date('now', '-{day_offset} days')"), [], |row| row.get(0)).unwrap();
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }
        let old_date: String = conn.query_row("SELECT date('now', '-30 days')", [], |row| row.get(0)).unwrap();
        create_test_attendance_record(&conn, child_id, &old_date, AttendanceStatus::Absent);

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 3).unwrap();

        assert!(candidates.is_empty(), "an absence older than the lookback window must never count toward the threshold");
    }

    #[test]
    fn find_children_with_frequent_attendance_status_only_considers_the_requested_status() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();
        create_test_attendance_record(&conn, child_id, &today, AttendanceStatus::Late);

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 1).unwrap();

        assert!(candidates.is_empty(), "a LATE record must never count toward an ABSENT-status query");
    }

    #[test]
    fn find_children_with_frequent_attendance_status_excludes_archived_children() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        set_child_status(&conn, child_id, ChildStatus::Archived);
        for day_offset in 0..3 {
            let date: String = conn.query_row(&format!("SELECT date('now', '-{day_offset} days')"), [], |row| row.get(0)).unwrap();
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 3).unwrap();

        assert!(candidates.is_empty(), "an archived child must never generate an attendance anomaly alert");
    }

    #[test]
    fn find_children_with_frequent_attendance_status_handles_multiple_children_in_one_batched_query() {
        let mut conn = setup_db();
        let flagged_child = create_test_child(&mut conn, "Doe");
        let unflagged_child = create_test_child(&mut conn, "Kadi");
        for day_offset in 0..3 {
            let date: String = conn.query_row(&format!("SELECT date('now', '-{day_offset} days')"), [], |row| row.get(0)).unwrap();
            create_test_attendance_record(&conn, flagged_child, &date, AttendanceStatus::Absent);
        }
        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();
        create_test_attendance_record(&conn, unflagged_child, &today, AttendanceStatus::Absent);

        let candidates = find_children_with_frequent_attendance_status(&conn, AttendanceStatus::Absent, 7, 3).unwrap();

        assert_eq!(candidates.len(), 1, "only the child meeting the threshold should be returned, from the one batched query");
        assert_eq!(candidates[0].child_id, flagged_child);
    }
}
