use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, Result as SqlResult};

/// How long a connection waits on a locked database before giving up.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens the SQLite database file at `path`, creating it if it does not
/// exist yet, and applies the standard pragma configuration.
pub(crate) fn open_connection(path: &Path) -> SqlResult<Connection> {
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

/// Applies the pragma settings appropriate for a single-user desktop
/// application: enforce foreign keys, use WAL journaling for good
/// read/write concurrency and HDD-friendly write patterns, relax
/// `synchronous` to NORMAL (safe under WAL), and fail fast instead of
/// hanging indefinitely when the database is briefly locked.
pub(crate) fn configure_connection(conn: &Connection) -> SqlResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_in_memory_database_can_be_configured() {
        let conn = Connection::open_in_memory().expect("open in-memory database");

        configure_connection(&conn).expect("configure pragmas");

        let foreign_keys: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("read foreign_keys pragma");
        assert_eq!(foreign_keys, 1);
    }
}
