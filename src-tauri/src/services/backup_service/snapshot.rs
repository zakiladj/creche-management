use std::path::Path;

use rusqlite::Connection;

use crate::error::AppError;

/// Creates a complete, consistent, standalone copy of the live
/// database at `dest_path`, using SQLite's own Online Backup API
/// (`Connection::backup`, the `backup` Cargo feature on `rusqlite`) —
/// never a raw file copy of the live `.sqlite` file. This is the
/// specific mechanism that makes it safe to snapshot a database that
/// is in WAL mode and potentially mid-transaction elsewhere: SQLite
/// itself coordinates the copy page-by-page against the live
/// connection, producing a destination file that is always a valid,
/// complete database — never a half-written one, regardless of what
/// else the application is doing with `conn` concurrently.
///
/// The caller is expected to hold the application's own connection
/// mutex only for the duration of this call (brief — a crèche-sized
/// database copies in well under a second even on the target
/// mechanical-HDD hardware) and release it immediately afterward;
/// everything downstream (hashing, zipping, the USB copy) operates on
/// the resulting standalone file, never on `conn` again.
pub(crate) fn create_sqlite_snapshot(conn: &Connection, dest_path: &Path) -> Result<(), AppError> {
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| {
            eprintln!("[backup] failed to create snapshot directory: {err}");
            AppError::Database("could not prepare the backup snapshot".to_string())
        })?;
    }

    conn.backup(rusqlite::MAIN_DB, dest_path, None::<fn(rusqlite::backup::Progress)>)
        .map_err(|err| {
            eprintln!("[backup] SQLite online backup failed: {err}");
            AppError::Database("could not create a consistent database snapshot".to_string())
        })
}

/// Verifies a *standalone snapshot file* (never the live database) is
/// structurally sound before it is packaged into an archive: SQLite's
/// own `PRAGMA integrity_check` and `PRAGMA foreign_key_check`, the
/// same two checks this phase's own spec names. Opens a short-lived,
/// separate connection to `snapshot_path` — never touches the live
/// `conn`.
pub(crate) fn verify_sqlite_snapshot(snapshot_path: &Path) -> Result<(), AppError> {
    let conn = Connection::open(snapshot_path).map_err(|err| {
        eprintln!("[backup] failed to open the database snapshot for verification: {err}");
        AppError::Database("the database snapshot could not be verified".to_string())
    })?;

    let integrity_result: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|err| {
            eprintln!("[backup] integrity_check query failed: {err}");
            AppError::Database("the database snapshot could not be verified".to_string())
        })?;
    if integrity_result != "ok" {
        eprintln!("[backup] snapshot failed integrity_check: {integrity_result}");
        return Err(AppError::Database("the database snapshot failed its integrity check".to_string()));
    }

    let mut statement = conn.prepare("PRAGMA foreign_key_check").map_err(|err| {
        eprintln!("[backup] foreign_key_check prepare failed: {err}");
        AppError::Database("the database snapshot could not be verified".to_string())
    })?;
    let violation_count = statement
        .query_map([], |_row| Ok(()))
        .map_err(|err| {
            eprintln!("[backup] foreign_key_check query failed: {err}");
            AppError::Database("the database snapshot could not be verified".to_string())
        })?
        .count();
    if violation_count > 0 {
        eprintln!("[backup] snapshot failed foreign_key_check: {violation_count} violation(s)");
        return Err(AppError::Database("the database snapshot failed its foreign key check".to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_source_db() -> (tempfile_dir::TempDir, Connection) {
        let temp_dir = tempfile_dir::TempDir::new("creche-backup-snapshot-test");
        let db_path = temp_dir.path().join("source.sqlite");
        let mut conn = Connection::open(&db_path).unwrap();
        crate::database::run_pending_migrations_for_tests(&mut conn).unwrap();
        (temp_dir, conn)
    }

    /// A tiny, local, dependency-free stand-in for a real temp-dir
    /// crate: this project has no `tempfile` dependency, and adding
    /// one purely for test scaffolding was judged unnecessary — every
    /// other test module in this codebase already builds its own
    /// scratch directories under `std::env::temp_dir()` by hand (see
    /// e.g. `pdf_service.rs`'s own tests), this just gives that same
    /// pattern an RAII cleanup wrapper for this one test module's
    /// convenience.
    mod tempfile_dir {
        use std::path::{Path, PathBuf};

        pub(crate) struct TempDir(PathBuf);

        impl TempDir {
            pub(crate) fn new(prefix: &str) -> Self {
                // A process-wide counter guarantees uniqueness: the clock
                // alone can return the same value to tests starting
                // simultaneously on parallel threads, which made two of
                // them share one directory and one database file.
                static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let unique = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let path = std::env::temp_dir().join(format!("{prefix}-{}", std::process::id())).join(format!(
                    "{}-{unique}",
                    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
                ));
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }

            pub(crate) fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn create_sqlite_snapshot_produces_a_readable_standalone_copy() {
        let (temp_dir, conn) = setup_source_db();
        let dest_path = temp_dir.path().join("snapshot.sqlite");

        create_sqlite_snapshot(&conn, &dest_path).unwrap();

        assert!(dest_path.exists());
        let snapshot_conn = Connection::open(&dest_path).unwrap();
        let table_exists: bool = snapshot_conn
            .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='children')", [], |row| row.get(0))
            .unwrap();
        assert!(table_exists, "the snapshot must contain the real schema");
    }

    #[test]
    fn create_sqlite_snapshot_captures_rows_already_inserted() {
        let (temp_dir, mut conn) = setup_source_db();
        crate::repositories::child_repository::insert_child(
            &mut conn,
            &crate::repositories::child_repository::NewChild {
                first_name: "Amel".to_string(),
                last_name: "Haddad".to_string(),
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
        .unwrap();

        let dest_path = temp_dir.path().join("snapshot.sqlite");
        create_sqlite_snapshot(&conn, &dest_path).unwrap();

        let snapshot_conn = Connection::open(&dest_path).unwrap();
        let count: i64 = snapshot_conn.query_row("SELECT COUNT(*) FROM children", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1);
    }

    /// `setup_source_db` (via `run_pending_migrations_for_tests`)
    /// configures its connection exactly the way the real production
    /// connection always is — including `journal_mode = WAL` (rule
    /// 34) — so every snapshot test in this module already exercises
    /// the Online Backup API against a WAL-mode source by
    /// construction. This test makes that guarantee explicit and
    /// named, rather than leaving it as an implicit side effect of
    /// the shared test setup helper.
    #[test]
    fn create_sqlite_snapshot_succeeds_against_a_wal_mode_source() {
        let (temp_dir, conn) = setup_source_db();
        let journal_mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0)).unwrap();
        assert_eq!(journal_mode.to_lowercase(), "wal", "the source connection must already be in WAL mode, same as production");

        let dest_path = temp_dir.path().join("snapshot.sqlite");
        create_sqlite_snapshot(&conn, &dest_path).unwrap();

        assert!(verify_sqlite_snapshot(&dest_path).is_ok(), "a snapshot taken from a WAL-mode source must still be a complete, valid database");
    }

    #[test]
    fn verify_sqlite_snapshot_accepts_a_healthy_snapshot() {
        let (temp_dir, conn) = setup_source_db();
        let dest_path = temp_dir.path().join("snapshot.sqlite");
        create_sqlite_snapshot(&conn, &dest_path).unwrap();

        assert!(verify_sqlite_snapshot(&dest_path).is_ok());
    }

    #[test]
    fn verify_sqlite_snapshot_rejects_a_file_that_is_not_a_database() {
        let temp_dir = tempfile_dir::TempDir::new("creche-backup-snapshot-bad-test");
        let bad_path = temp_dir.path().join("not-a-database.sqlite");
        std::fs::write(&bad_path, b"this is not a sqlite file").unwrap();

        let result = verify_sqlite_snapshot(&bad_path);
        assert!(result.is_err());
    }
}
