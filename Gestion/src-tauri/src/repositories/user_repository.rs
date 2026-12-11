//! Repository layer for `users` (Phase 16.1) — the only place SQL for
//! this table is written (rule 35). `password_hash` is read ONLY by
//! `find_credentials_by_username` (into the non-`Serialize`
//! `UserCredentials` projection) — every other function here returns
//! the frontend-safe `User`, which has no such column at all.
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::user::{User, UserCredentials, UserRole};

const SELECT_COLUMNS: &str = "id, full_name, username, role, is_active, created_at, updated_at";

fn map_row_to_user(row: &Row) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        full_name: row.get(1)?,
        username: row.get(2)?,
        role: row.get(3)?,
        is_active: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

/// Already-validated data for `create_user` — `password_hash` is
/// always an Argon2id hash computed by `auth_service`, never a
/// plaintext password.
pub(crate) struct NewUser {
    pub full_name: String,
    pub username: String,
    pub password_hash: String,
    pub role: UserRole,
}

pub(crate) fn create_user(conn: &Connection, data: &NewUser) -> rusqlite::Result<User> {
    conn.execute(
        "INSERT INTO users (full_name, username, password_hash, role, is_active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (&data.full_name, &data.username, &data.password_hash, &data.role),
    )?;
    let id = conn.last_insert_rowid();
    get_user_by_id(conn, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

pub(crate) fn get_user_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<User>> {
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM users WHERE id = ?1"), [id], map_row_to_user).optional()
}

/// The one place `password_hash` is ever read — into a deliberately
/// non-`Serialize` projection consumed only by `auth_service::login`'s
/// own Argon2id verification step.
pub(crate) fn find_credentials_by_username(conn: &Connection, username: &str) -> rusqlite::Result<Option<UserCredentials>> {
    conn.query_row(
        "SELECT id, password_hash, is_active FROM users WHERE username = ?1",
        [username],
        |row| Ok(UserCredentials { id: row.get(0)?, password_hash: row.get(1)?, is_active: row.get(2)? }),
    )
    .optional()
}

/// Cheap, indexed, single-row lookup backing every authorization
/// check (`auth.rs`) — deliberately narrower than `get_user_by_id`
/// (2 columns, not 7) since this runs on nearly every protected
/// command. Re-read fresh on every check rather than cached, so a
/// deactivation or role change is reflected immediately — see
/// `auth.rs`'s own "no session permission cache" design note.
pub(crate) fn find_role_and_active_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<(UserRole, bool)>> {
    conn.query_row("SELECT role, is_active FROM users WHERE id = ?1", [id], |row| Ok((row.get(0)?, row.get(1)?))).optional()
}

pub(crate) fn username_exists(conn: &Connection, username: &str, exclude_user_id: Option<i64>) -> rusqlite::Result<bool> {
    match exclude_user_id {
        Some(id) => conn.query_row("SELECT EXISTS(SELECT 1 FROM users WHERE username = ?1 AND id != ?2)", (username, id), |row| row.get(0)),
        None => conn.query_row("SELECT EXISTS(SELECT 1 FROM users WHERE username = ?1)", [username], |row| row.get(0)),
    }
}

/// Total number of users ever created (active or not) — `0` is what
/// triggers First Admin Setup. Never affected by `is_active`, unlike
/// most other counts in this project — a deactivated user still means
/// "this installation has already been initialized."
pub(crate) fn count_users(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))
}

/// Backs the "last active Admin cannot be disabled" rule — counted
/// fresh on every attempt, never cached, since this is exactly the
/// kind of check that must never be allowed to go stale.
pub(crate) fn count_active_admins(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM users WHERE role = 'ADMIN' AND is_active = 1", [], |row| row.get(0))
}

pub(crate) fn list_users(conn: &Connection) -> rusqlite::Result<Vec<User>> {
    let mut statement = conn.prepare(&format!("SELECT {SELECT_COLUMNS} FROM users ORDER BY full_name ASC, id ASC"))?;
    let items = statement.query_map([], map_row_to_user)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

pub(crate) fn update_profile(conn: &Connection, id: i64, full_name: &str, username: &str) -> rusqlite::Result<Option<User>> {
    let affected = conn.execute(
        "UPDATE users SET full_name = ?1, username = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?3",
        (full_name, username, id),
    )?;
    if affected == 0 {
        return Ok(None);
    }
    get_user_by_id(conn, id)
}

pub(crate) fn set_active(conn: &Connection, id: i64, is_active: bool) -> rusqlite::Result<Option<User>> {
    let affected = conn.execute(
        "UPDATE users SET is_active = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (is_active, id),
    )?;
    if affected == 0 {
        return Ok(None);
    }
    get_user_by_id(conn, id)
}

pub(crate) fn update_password_hash(conn: &Connection, id: i64, password_hash: &str) -> rusqlite::Result<bool> {
    let affected = conn.execute(
        "UPDATE users SET password_hash = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        (password_hash, id),
    )?;
    Ok(affected > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn new_admin(username: &str) -> NewUser {
        NewUser { full_name: "Yasmine Belkacem".to_string(), username: username.to_string(), password_hash: "hash".to_string(), role: UserRole::Admin }
    }

    #[test]
    fn create_user_persists_and_defaults_to_active() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        assert!(user.is_active);
        assert_eq!(user.role, UserRole::Admin);
        assert_eq!(user.username, "admin1");
    }

    #[test]
    fn username_uniqueness_is_enforced_at_the_database_level() {
        let conn = setup_db();
        create_user(&conn, &new_admin("admin1")).unwrap();

        let result = create_user(&conn, &new_admin("admin1"));

        assert!(result.is_err(), "a duplicate username must be rejected by the UNIQUE index");
    }

    #[test]
    fn find_credentials_by_username_returns_the_hash_for_verification() {
        let conn = setup_db();
        let user = create_user(&conn, &NewUser { full_name: "Yasmine".to_string(), username: "admin1".to_string(), password_hash: "argon2-hash".to_string(), role: UserRole::Admin }).unwrap();

        let credentials = find_credentials_by_username(&conn, "admin1").unwrap().unwrap();

        assert_eq!(credentials.id, user.id);
        assert_eq!(credentials.password_hash, "argon2-hash");
        assert!(credentials.is_active);
    }

    #[test]
    fn find_credentials_by_username_returns_none_for_an_unknown_username() {
        let conn = setup_db();
        assert!(find_credentials_by_username(&conn, "nobody").unwrap().is_none());
    }

    #[test]
    fn count_users_reflects_every_user_regardless_of_active_state() {
        let conn = setup_db();
        assert_eq!(count_users(&conn).unwrap(), 0, "a fresh database has zero users");

        let user = create_user(&conn, &new_admin("admin1")).unwrap();
        set_active(&conn, user.id, false).unwrap();

        assert_eq!(count_users(&conn).unwrap(), 1, "a deactivated user still counts toward initialization state");
    }

    #[test]
    fn count_active_admins_excludes_inactive_and_assistant_rows() {
        let conn = setup_db();
        let admin = create_user(&conn, &new_admin("admin1")).unwrap();
        create_user(&conn, &NewUser { full_name: "Sara".to_string(), username: "assistant1".to_string(), password_hash: "hash".to_string(), role: UserRole::Assistant }).unwrap();
        let second_admin = create_user(&conn, &new_admin("admin2")).unwrap();
        set_active(&conn, second_admin.id, false).unwrap();

        assert_eq!(count_active_admins(&conn).unwrap(), 1);
        assert!(get_user_by_id(&conn, admin.id).unwrap().unwrap().is_active);
    }

    #[test]
    fn username_exists_excludes_the_given_user_id() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        assert!(username_exists(&conn, "admin1", None).unwrap());
        assert!(!username_exists(&conn, "admin1", Some(user.id)).unwrap(), "excluding the user's own id must not flag their own username as a conflict");
    }

    #[test]
    fn update_profile_changes_full_name_and_username() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        let updated = update_profile(&conn, user.id, "Nouveau Nom", "admin1renamed").unwrap().unwrap();

        assert_eq!(updated.full_name, "Nouveau Nom");
        assert_eq!(updated.username, "admin1renamed");
    }

    #[test]
    fn set_active_toggles_the_flag() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        let deactivated = set_active(&conn, user.id, false).unwrap().unwrap();
        assert!(!deactivated.is_active);

        let reactivated = set_active(&conn, user.id, true).unwrap().unwrap();
        assert!(reactivated.is_active);
    }

    #[test]
    fn update_password_hash_replaces_the_stored_hash() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        let changed = update_password_hash(&conn, user.id, "new-hash").unwrap();

        assert!(changed);
        let credentials = find_credentials_by_username(&conn, "admin1").unwrap().unwrap();
        assert_eq!(credentials.password_hash, "new-hash");
    }

    #[test]
    fn find_role_and_active_by_id_is_cheap_and_accurate() {
        let conn = setup_db();
        let user = create_user(&conn, &new_admin("admin1")).unwrap();

        let (role, is_active) = find_role_and_active_by_id(&conn, user.id).unwrap().unwrap();

        assert_eq!(role, UserRole::Admin);
        assert!(is_active);
        assert!(find_role_and_active_by_id(&conn, 999).unwrap().is_none());
    }
}
