//! Repository layer for Backup & Restore (Phase 17). `backup_settings`
//! is a genuine singleton (see `SETTINGS_ID`, mirroring
//! `creche_settings_repository::SETTINGS_ID`'s own pattern) — unlike
//! `creche_settings`, the migration itself seeds the one row, so a
//! fetch here never returns `Option`. `backup_runs` is this feature's
//! own history, updated in place as each run's local/USB legs finish.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::backup::{BackupLocalStatus, BackupRun, BackupRunKind, BackupSettings, BackupUsbStatus};

pub(crate) const SETTINGS_ID: i64 = 1;

const SETTINGS_COLUMNS: &str = "id, auto_backup_enabled, local_destination_path, usb_destination_path, \
     usb_identity_token, last_local_backup_at, last_usb_backup_at, usb_pending, created_at, updated_at";

const RUN_COLUMNS: &str = "id, kind, started_at, finished_at, local_status, local_archive_path, \
     local_archive_sha256, local_error, usb_status, usb_archive_path, usb_archive_sha256, usb_error, created_at";

/// Already-validated data ready to overwrite the settings row. Mirrors
/// `UpdatedCrecheSettings`'s shape. Never includes `usb_identity_token`/
/// `last_local_backup_at`/`last_usb_backup_at`/`usb_pending` — those
/// are only ever advanced by the backup process itself, never by the
/// user editing the settings form directly.
pub(crate) struct UpdatedBackupSettings {
    pub auto_backup_enabled: bool,
    pub local_destination_path: Option<String>,
    pub usb_destination_path: Option<String>,
}

fn map_row_to_backup_settings(row: &Row) -> rusqlite::Result<BackupSettings> {
    Ok(BackupSettings {
        id: row.get(0)?,
        auto_backup_enabled: row.get(1)?,
        local_destination_path: row.get(2)?,
        usb_destination_path: row.get(3)?,
        usb_identity_token: row.get(4)?,
        last_local_backup_at: row.get(5)?,
        last_usb_backup_at: row.get(6)?,
        usb_pending: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn map_row_to_backup_run(row: &Row) -> rusqlite::Result<BackupRun> {
    Ok(BackupRun {
        id: row.get(0)?,
        kind: row.get(1)?,
        started_at: row.get(2)?,
        finished_at: row.get(3)?,
        local_status: row.get(4)?,
        local_archive_path: row.get(5)?,
        local_archive_sha256: row.get(6)?,
        local_error: row.get(7)?,
        usb_status: row.get(8)?,
        usb_archive_path: row.get(9)?,
        usb_archive_sha256: row.get(10)?,
        usb_error: row.get(11)?,
        created_at: row.get(12)?,
    })
}

/// Fetches the singleton settings row. Always exists — migration 0018
/// seeds it — so, unlike `creche_settings_repository::get_creche_settings`,
/// this never returns `Option`. A missing row would be a genuine data
/// -integrity bug, surfaced as `rusqlite::Error::QueryReturnedNoRows`
/// rather than silently papered over.
pub(crate) fn get_backup_settings(conn: &Connection) -> rusqlite::Result<BackupSettings> {
    conn.query_row(
        &format!("SELECT {SETTINGS_COLUMNS} FROM backup_settings WHERE id = ?1"),
        [SETTINGS_ID],
        map_row_to_backup_settings,
    )
}

/// Overwrites the user-editable fields only — never touches
/// `usb_identity_token`/`last_local_backup_at`/`last_usb_backup_at`/
/// `usb_pending`. Resets `usb_identity_token` to `NULL` whenever the
/// USB destination path itself changes (a new/different destination
/// has no identity marker yet — one is written the next time a USB
/// backup actually succeeds there, see `destination.rs`), so a stale
/// token from a previous destination can never be mistaken for the
/// new one's.
pub(crate) fn update_backup_settings(conn: &Connection, data: &UpdatedBackupSettings) -> rusqlite::Result<BackupSettings> {
    let current = get_backup_settings(conn)?;
    let destination_changed = current.usb_destination_path != data.usb_destination_path;

    conn.execute(
        "UPDATE backup_settings SET
            auto_backup_enabled = ?1,
            local_destination_path = ?2,
            usb_destination_path = ?3,
            usb_identity_token = CASE WHEN ?4 THEN NULL ELSE usb_identity_token END,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?5",
        (
            data.auto_backup_enabled,
            &data.local_destination_path,
            &data.usb_destination_path,
            destination_changed,
            SETTINGS_ID,
        ),
    )?;

    get_backup_settings(conn)
}

/// Writes (or overwrites) the USB destination's identity token —
/// called only once a USB backup has actually succeeded there for the
/// first time.
pub(crate) fn set_usb_identity_token(conn: &Connection, token: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_settings SET usb_identity_token = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (token, SETTINGS_ID),
    )?;
    Ok(())
}

/// Records a successful local backup's timestamp.
pub(crate) fn mark_local_backup_succeeded(conn: &Connection, finished_at: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_settings SET last_local_backup_at = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (finished_at, SETTINGS_ID),
    )?;
    Ok(())
}

/// Records a successful USB copy's timestamp and clears the pending flag.
pub(crate) fn mark_usb_backup_succeeded(conn: &Connection, finished_at: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_settings SET last_usb_backup_at = ?1, usb_pending = 0, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (finished_at, SETTINGS_ID),
    )?;
    Ok(())
}

/// Marks the USB copy as still outstanding (drive disconnected,
/// unwritable, …) so the next backup attempt retries it from the
/// already-verified local archive.
pub(crate) fn set_usb_pending(conn: &Connection, pending: bool) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_settings SET usb_pending = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (pending, SETTINGS_ID),
    )?;
    Ok(())
}

/// Whether a weekly backup is due *right now*: auto-backup is
/// enabled, and either no local backup has ever succeeded or at least
/// `interval_days` have elapsed since the last one that did. Computed
/// entirely in SQLite via `julianday('now')` — the same "let SQLite do
/// date arithmetic, no date/time crate needed" convention this
/// project already uses for `compute_end_date` — so this is immune to
/// a naive string-prefix date comparison and correctly accounts for
/// the host clock's own notion of "now" (including a system clock
/// change: if the clock is moved backward, a backup already overdue
/// under the old clock might briefly appear not-yet-due again, and
/// vice versa for a forward jump — an accepted, disclosed limitation
/// of using the wall clock at all, no different from how every other
/// "expiring soon"/"overdue" calculation in this project already
/// behaves).
pub(crate) fn is_backup_due(conn: &Connection, interval_days: i64) -> rusqlite::Result<bool> {
    let settings = get_backup_settings(conn)?;
    if !settings.auto_backup_enabled {
        return Ok(false);
    }

    match settings.last_local_backup_at {
        None => Ok(true),
        Some(last) => conn.query_row(
            "SELECT (julianday('now') - julianday(?1)) >= ?2",
            (last, interval_days),
            |row| row.get(0),
        ),
    }
}

/// Inserts a new `backup_runs` row in the `RUNNING`/`NOT_APPLICABLE`
/// starting state and returns it. `usb_status` starts `NOT_APPLICABLE`
/// regardless of whether a USB destination is configured — the
/// backup service itself upgrades it to `PENDING` once it knows
/// whether a USB copy will actually be attempted this run.
pub(crate) fn insert_backup_run(conn: &Connection, kind: BackupRunKind) -> rusqlite::Result<BackupRun> {
    conn.execute(
        "INSERT INTO backup_runs (kind, started_at, local_status, usb_status, created_at)
         VALUES (?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'RUNNING', 'NOT_APPLICABLE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        [kind],
    )?;

    let id = conn.last_insert_rowid();
    get_backup_run(conn, id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
}

/// Fetches one run by id, or `Ok(None)` if it does not exist.
pub(crate) fn get_backup_run(conn: &Connection, id: i64) -> rusqlite::Result<Option<BackupRun>> {
    conn.query_row(&format!("SELECT {RUN_COLUMNS} FROM backup_runs WHERE id = ?1"), [id], map_row_to_backup_run).optional()
}

/// Updates only the local leg's outcome — never touches the USB
/// columns, so a USB retry later can still see this run's local
/// archive path/hash untouched.
pub(crate) fn update_local_leg(
    conn: &Connection,
    run_id: i64,
    status: BackupLocalStatus,
    archive_path: Option<&str>,
    archive_sha256: Option<&str>,
    error: Option<&str>,
    finished_at: Option<&str>,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_runs SET
            local_status = ?1,
            local_archive_path = ?2,
            local_archive_sha256 = ?3,
            local_error = ?4,
            finished_at = COALESCE(?5, finished_at)
         WHERE id = ?6",
        (status, archive_path, archive_sha256, error, finished_at, run_id),
    )?;
    Ok(())
}

/// Updates only the USB leg's outcome — see `update_local_leg`.
pub(crate) fn update_usb_leg(
    conn: &Connection,
    run_id: i64,
    status: BackupUsbStatus,
    archive_path: Option<&str>,
    archive_sha256: Option<&str>,
    error: Option<&str>,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE backup_runs SET usb_status = ?1, usb_archive_path = ?2, usb_archive_sha256 = ?3, usb_error = ?4 WHERE id = ?5",
        (status, archive_path, archive_sha256, error, run_id),
    )?;
    Ok(())
}

/// Returns the most recent `limit` backup runs, newest first — the
/// backup history view. Deliberately unpaginated beyond a small fixed
/// cap: this project's own backup history is bounded by how often a
/// crèche actually runs a backup (at most weekly plus occasional
/// manual ones), never large enough to need `LIMIT`/`OFFSET` paging.
pub(crate) fn list_backup_runs(conn: &Connection, limit: i64) -> rusqlite::Result<Vec<BackupRun>> {
    let mut statement = conn.prepare(&format!("SELECT {RUN_COLUMNS} FROM backup_runs ORDER BY started_at DESC, id DESC LIMIT ?1"))?;
    let items = statement.query_map([limit], map_row_to_backup_run)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Startup recovery sweep (Phase 17's own "detect and recover from
/// incomplete backup attempts" requirement): any run still showing
/// `local_status = 'RUNNING'` means the application crashed or was
/// force-closed mid-backup — it can never finish on its own, so this
/// marks it `INTERRUPTED` (never `FAILED`, to keep the distinction
/// between "the backup process itself reported an error" and "we
/// never heard back from it again" honest) and returns how many rows
/// were affected, so the caller can also clean up any orphaned
/// staging files for those specific runs.
pub(crate) fn mark_interrupted_runs(conn: &Connection) -> rusqlite::Result<Vec<i64>> {
    let mut statement = conn.prepare("SELECT id FROM backup_runs WHERE local_status = 'RUNNING'")?;
    let ids: Vec<i64> = statement.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?;

    if !ids.is_empty() {
        conn.execute(
            "UPDATE backup_runs SET local_status = 'INTERRUPTED', finished_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE local_status = 'RUNNING'",
            [],
        )?;
    }

    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    #[test]
    fn get_backup_settings_returns_the_seeded_singleton_row() {
        let conn = setup_db();
        let settings = get_backup_settings(&conn).unwrap();

        assert_eq!(settings.id, SETTINGS_ID);
        assert!(!settings.auto_backup_enabled);
        assert_eq!(settings.local_destination_path, None);
        assert_eq!(settings.usb_destination_path, None);
        assert!(!settings.usb_pending);
    }

    #[test]
    fn update_backup_settings_overwrites_editable_fields() {
        let conn = setup_db();
        let updated = update_backup_settings(
            &conn,
            &UpdatedBackupSettings {
                auto_backup_enabled: true,
                local_destination_path: Some("/Users/test/Backups".to_string()),
                usb_destination_path: Some("/Volumes/USB".to_string()),
            },
        )
        .unwrap();

        assert!(updated.auto_backup_enabled);
        assert_eq!(updated.local_destination_path.as_deref(), Some("/Users/test/Backups"));
        assert_eq!(updated.usb_destination_path.as_deref(), Some("/Volumes/USB"));
    }

    #[test]
    fn update_backup_settings_clears_the_usb_identity_token_when_the_destination_changes() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings {
                auto_backup_enabled: false,
                local_destination_path: None,
                usb_destination_path: Some("/Volumes/USB-A".to_string()),
            },
        )
        .unwrap();
        set_usb_identity_token(&conn, "token-a").unwrap();
        assert_eq!(get_backup_settings(&conn).unwrap().usb_identity_token.as_deref(), Some("token-a"));

        let updated = update_backup_settings(
            &conn,
            &UpdatedBackupSettings {
                auto_backup_enabled: false,
                local_destination_path: None,
                usb_destination_path: Some("/Volumes/USB-B".to_string()),
            },
        )
        .unwrap();

        assert_eq!(updated.usb_identity_token, None, "a changed destination must invalidate the old identity token");
    }

    #[test]
    fn update_backup_settings_keeps_the_usb_identity_token_when_the_destination_is_unchanged() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings {
                auto_backup_enabled: false,
                local_destination_path: None,
                usb_destination_path: Some("/Volumes/USB".to_string()),
            },
        )
        .unwrap();
        set_usb_identity_token(&conn, "token-a").unwrap();

        let updated = update_backup_settings(
            &conn,
            &UpdatedBackupSettings {
                auto_backup_enabled: true,
                local_destination_path: Some("/local".to_string()),
                usb_destination_path: Some("/Volumes/USB".to_string()),
            },
        )
        .unwrap();

        assert_eq!(updated.usb_identity_token.as_deref(), Some("token-a"));
    }

    #[test]
    fn is_backup_due_is_false_when_auto_backup_is_disabled() {
        let conn = setup_db();
        assert!(!is_backup_due(&conn, 7).unwrap());
    }

    #[test]
    fn is_backup_due_is_true_when_enabled_and_never_backed_up() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings { auto_backup_enabled: true, local_destination_path: None, usb_destination_path: None },
        )
        .unwrap();

        assert!(is_backup_due(&conn, 7).unwrap());
    }

    #[test]
    fn is_backup_due_is_false_right_after_a_successful_backup() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings { auto_backup_enabled: true, local_destination_path: None, usb_destination_path: None },
        )
        .unwrap();
        let now: String = conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| row.get(0)).unwrap();
        mark_local_backup_succeeded(&conn, &now).unwrap();

        assert!(!is_backup_due(&conn, 7).unwrap());
    }

    #[test]
    fn is_backup_due_is_true_after_the_interval_has_elapsed() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings { auto_backup_enabled: true, local_destination_path: None, usb_destination_path: None },
        )
        .unwrap();
        let eight_days_ago: String =
            conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-8 days')", [], |row| row.get(0)).unwrap();
        mark_local_backup_succeeded(&conn, &eight_days_ago).unwrap();

        assert!(is_backup_due(&conn, 7).unwrap());
    }

    #[test]
    fn is_backup_due_is_false_before_the_interval_has_elapsed() {
        let conn = setup_db();
        update_backup_settings(
            &conn,
            &UpdatedBackupSettings { auto_backup_enabled: true, local_destination_path: None, usb_destination_path: None },
        )
        .unwrap();
        let three_days_ago: String =
            conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-3 days')", [], |row| row.get(0)).unwrap();
        mark_local_backup_succeeded(&conn, &three_days_ago).unwrap();

        assert!(!is_backup_due(&conn, 7).unwrap());
    }

    #[test]
    fn insert_backup_run_starts_in_the_running_not_applicable_state() {
        let conn = setup_db();
        let run = insert_backup_run(&conn, BackupRunKind::Manual).unwrap();

        assert_eq!(run.kind, BackupRunKind::Manual);
        assert_eq!(run.local_status, BackupLocalStatus::Running);
        assert_eq!(run.usb_status, BackupUsbStatus::NotApplicable);
        assert_eq!(run.finished_at, None);
    }

    #[test]
    fn update_local_leg_never_touches_the_usb_columns() {
        let conn = setup_db();
        let run = insert_backup_run(&conn, BackupRunKind::Scheduled).unwrap();
        update_usb_leg(&conn, run.id, BackupUsbStatus::Pending, None, None, Some("drive not found")).unwrap();

        update_local_leg(&conn, run.id, BackupLocalStatus::Success, Some("/backups/a.zip"), Some("abc123"), None, Some("2026-10-11T00:00:00.000Z")).unwrap();

        let updated = get_backup_run(&conn, run.id).unwrap().unwrap();
        assert_eq!(updated.local_status, BackupLocalStatus::Success);
        assert_eq!(updated.local_archive_path.as_deref(), Some("/backups/a.zip"));
        assert_eq!(updated.usb_status, BackupUsbStatus::Pending, "updating the local leg must never clobber the USB leg");
        assert_eq!(updated.usb_error.as_deref(), Some("drive not found"));
    }

    #[test]
    fn mark_interrupted_runs_only_affects_rows_still_running() {
        let conn = setup_db();
        let finished = insert_backup_run(&conn, BackupRunKind::Manual).unwrap();
        update_local_leg(&conn, finished.id, BackupLocalStatus::Success, Some("/a.zip"), Some("abc"), None, Some("2026-10-11T00:00:00.000Z")).unwrap();
        let crashed = insert_backup_run(&conn, BackupRunKind::Scheduled).unwrap();

        let interrupted_ids = mark_interrupted_runs(&conn).unwrap();

        assert_eq!(interrupted_ids, vec![crashed.id]);
        assert_eq!(get_backup_run(&conn, crashed.id).unwrap().unwrap().local_status, BackupLocalStatus::Interrupted);
        assert_eq!(get_backup_run(&conn, finished.id).unwrap().unwrap().local_status, BackupLocalStatus::Success, "an already-finished run must never be touched");
    }

    #[test]
    fn list_backup_runs_returns_newest_first() {
        let conn = setup_db();
        let first = insert_backup_run(&conn, BackupRunKind::Manual).unwrap();
        let second = insert_backup_run(&conn, BackupRunKind::Scheduled).unwrap();

        let runs = list_backup_runs(&conn, 10).unwrap();

        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].id, second.id);
        assert_eq!(runs[1].id, first.id);
    }

    #[test]
    fn set_usb_pending_and_mark_usb_backup_succeeded_update_settings() {
        let conn = setup_db();
        set_usb_pending(&conn, true).unwrap();
        assert!(get_backup_settings(&conn).unwrap().usb_pending);

        let now: String = conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| row.get(0)).unwrap();
        mark_usb_backup_succeeded(&conn, &now).unwrap();

        let settings = get_backup_settings(&conn).unwrap();
        assert!(!settings.usb_pending);
        assert_eq!(settings.last_usb_backup_at.as_deref(), Some(now.as_str()));
    }
}
