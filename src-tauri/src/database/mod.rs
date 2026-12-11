mod connection;
mod migrations;

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::{Connection, Result as SqlResult};
use tauri::{AppHandle, Manager};

const DATABASE_DIR_NAME: &str = "database";
const DATABASE_FILE_NAME: &str = "creche.sqlite";

/// Tauri-managed application state holding the single, long-lived SQLite
/// connection. Never exposed to the frontend directly; only Rust command
/// handlers reach into it, via `commands::child_commands`.
pub(crate) struct DbState(pub(crate) Mutex<Connection>);

/// Initializes the database for this application run:
/// resolves the app-local data directory, creates the `database/` folder
/// if missing, opens (or creates) `creche.sqlite`, configures pragmas, and
/// runs any pending migrations. Called once from the Tauri `setup` hook.
pub(crate) fn init(app: &AppHandle) -> Result<DbState, String> {
    let db_path = resolve_database_path(app)?;

    let mut conn = connection::open_connection(&db_path)
        .map_err(|err| format!("failed to open database at {}: {err}", db_path.display()))?;

    migrations::run_pending_migrations(&mut conn)
        .map_err(|err| format!("failed to run database migrations: {err}"))?;

    health_check(&conn).map_err(|err| format!("database health check failed: {err}"))?;

    Ok(DbState(Mutex::new(conn)))
}

/// Resolves `<app-local-data-dir>/database/creche.sqlite`, creating the
/// `database` directory if it does not exist yet. The caller never needs to
/// create any folder manually.
fn resolve_database_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|err| format!("could not resolve the application data directory: {err}"))?;

    let database_dir = app_data_dir.join(DATABASE_DIR_NAME);
    fs::create_dir_all(&database_dir)
        .map_err(|err| format!("could not create the database directory: {err}"))?;

    Ok(database_dir.join(DATABASE_FILE_NAME))
}

/// Small backend-only sanity check, run once at startup: confirms the
/// connection responds, that migration 1 is recorded, and that the
/// `children` table exists. Not exposed to the UI.
fn health_check(conn: &Connection) -> SqlResult<()> {
    conn.query_row("SELECT 1", [], |_| Ok(()))?;

    let migration_1_applied: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
        [],
        |row| row.get(0),
    )?;
    if !migration_1_applied {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }

    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'children'",
        [],
        |_| Ok(()),
    )?;

    Ok(())
}

/// Test-only entry point letting other modules' unit tests run the real
/// migration set against their own isolated in-memory connection, without
/// making the `migrations` module itself part of the crate's public(crate)
/// surface. Applies the same pragmas `init` does (via `configure_connection`,
/// most importantly `foreign_keys = ON`) before running migrations, in the
/// same order `init` uses — so a test's FK behavior matches production
/// instead of silently running unenforced (2026-09-29 Health Audit, Medium
/// finding #2). `journal_mode = WAL` is a no-op on an in-memory database
/// (SQLite ignores it there), so this is safe to apply unconditionally.
#[cfg(test)]
pub(crate) fn run_pending_migrations_for_tests(conn: &mut Connection) -> SqlResult<()> {
    connection::configure_connection(conn)?;
    migrations::run_pending_migrations(conn)
}

/// How many migrations this build knows about — see
/// `migrations::count`'s own doc comment (Phase 17's backup
/// manifest/restore-compatibility check).
pub(crate) fn migration_count() -> i64 {
    migrations::count()
}
