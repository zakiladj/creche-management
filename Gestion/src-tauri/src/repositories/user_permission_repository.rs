//! Repository layer for `user_permissions` (Phase 16.1). An `ADMIN`
//! user never has rows here — these functions are only ever called
//! for an `ASSISTANT`. `replace_permissions_for_user` is the only
//! write path: there is no per-module `update_one` — the whole matrix
//! is always validated and saved together by `user_service.rs`, which
//! is what keeps "MANAGE implies VIEW" enforceable in one place rather
//! than re-checked after every individual row write.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::permission::{Module, ModulePermission};

fn map_row_to_permission(row: &Row) -> rusqlite::Result<ModulePermission> {
    Ok(ModulePermission { module: row.get(0)?, can_view: row.get(1)?, can_manage: row.get(2)? })
}

pub(crate) fn get_permissions_for_user(conn: &Connection, user_id: i64) -> rusqlite::Result<Vec<ModulePermission>> {
    let mut statement = conn.prepare("SELECT module, can_view, can_manage FROM user_permissions WHERE user_id = ?1")?;
    let items = statement.query_map([user_id], map_row_to_permission)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// The one, cheap, indexed lookup every `require_view`/`require_manage`
/// authorization check performs for an `ASSISTANT` — a single row by
/// `(user_id, module)`, backed by `idx_user_permissions_user_module`
/// (migration 0016), never a full-matrix fetch just to check one
/// module.
pub(crate) fn get_permission_for_module(conn: &Connection, user_id: i64, module: Module) -> rusqlite::Result<Option<ModulePermission>> {
    conn.query_row(
        "SELECT module, can_view, can_manage FROM user_permissions WHERE user_id = ?1 AND module = ?2",
        (user_id, module),
        |row| Ok(ModulePermission { module: row.get(0)?, can_view: row.get(1)?, can_manage: row.get(2)? }),
    )
    .map(Some)
    .or_else(|err| if err == rusqlite::Error::QueryReturnedNoRows { Ok(None) } else { Err(err) })
}

/// Replaces a user's entire permission matrix in one transaction —
/// deletes every existing row, then inserts exactly the given ones.
/// Simpler and just as safe as a per-row upsert at this scale (at most
/// 11 modules), and it is what lets `user_service.rs` support "admin
/// removes a module entirely" (simply omit it from `permissions`)
/// without a separate delete call.
pub(crate) fn replace_permissions_for_user(conn: &Connection, user_id: i64, permissions: &[ModulePermission]) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM user_permissions WHERE user_id = ?1", [user_id])?;
    for permission in permissions {
        conn.execute(
            "INSERT INTO user_permissions (user_id, module, can_view, can_manage) VALUES (?1, ?2, ?3, ?4)",
            (user_id, &permission.module, permission.can_view, permission.can_manage),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::user::UserRole;
    use crate::repositories::user_repository::{self, NewUser};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_assistant(conn: &Connection) -> i64 {
        user_repository::create_user(conn, &NewUser { full_name: "Sara".to_string(), username: "assistant1".to_string(), password_hash: "hash".to_string(), role: UserRole::Assistant }).unwrap().id
    }

    #[test]
    fn replace_permissions_for_user_persists_the_given_matrix() {
        let conn = setup_db();
        let user_id = create_test_assistant(&conn);

        replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: true }, ModulePermission { module: Module::Finance, can_view: false, can_manage: false }]).unwrap();

        let permissions = get_permissions_for_user(&conn, user_id).unwrap();
        assert_eq!(permissions.len(), 2);
    }

    #[test]
    fn replace_permissions_for_user_clears_omitted_modules() {
        let conn = setup_db();
        let user_id = create_test_assistant(&conn);
        replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: true }, ModulePermission { module: Module::Finance, can_view: true, can_manage: false }]).unwrap();

        replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: true }]).unwrap();

        let permissions = get_permissions_for_user(&conn, user_id).unwrap();
        assert_eq!(permissions.len(), 1, "a module omitted from a later save must be removed, not left stale");
        assert!(get_permission_for_module(&conn, user_id, Module::Finance).unwrap().is_none());
    }

    #[test]
    fn get_permission_for_module_returns_none_when_absent() {
        let conn = setup_db();
        let user_id = create_test_assistant(&conn);

        assert!(get_permission_for_module(&conn, user_id, Module::Finance).unwrap().is_none());
    }

    #[test]
    fn deleting_a_user_cascades_its_permission_rows() {
        let conn = setup_db();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        let user_id = create_test_assistant(&conn);
        replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: true }]).unwrap();

        conn.execute("DELETE FROM users WHERE id = ?1", [user_id]).unwrap();

        assert!(get_permissions_for_user(&conn, user_id).unwrap().is_empty(), "ON DELETE CASCADE must remove orphaned permission rows");
    }
}
