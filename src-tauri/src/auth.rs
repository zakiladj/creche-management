//! Centralized authorization policy engine (Phase 16.1) — the ONE
//! place every protected Tauri command checks "is someone logged in,
//! and are they allowed to do this." Commands never re-implement this
//! logic inline; they call exactly one of the four functions below.
//!
//! **Session design**: a single, process-wide, in-memory slot holding
//! only the logged-in user's `id` (`AuthState`) — never a token, never
//! persisted to disk, never surviving an app restart (restarting the
//! app always returns to the login screen, which is the desired,
//! simplest behavior for a single-workstation desktop app). Nothing
//! else is cached: `role`/`is_active`/the permission matrix are always
//! re-read fresh from SQLite on every single authorization check, via
//! one or two tiny indexed single-row lookups
//! (`user_repository::find_role_and_active_by_id`,
//! `user_permission_repository::get_permission_for_module`). This is a
//! deliberate choice over a richer in-memory permission cache: at this
//! application's realistic scale (one active session, at most ~11
//! permission rows per Assistant), the query cost is negligible —
//! microseconds, the same cost class as the `lock_connection` every
//! command already pays — while a cache would require inventing and
//! testing a staleness-invalidation mechanism for a benefit that does
//! not matter until this app has an access pattern it structurally
//! cannot have (a single desktop process, one logged-in user at a
//! time). The practical result: a permission change by an Admin, or a
//! user being deactivated, takes effect on that user's very next
//! command — not "eventually," not "after re-login," immediately,
//! with zero extra code.
//!
//! Functions here take `&AuthState` (a plain reference), never
//! `tauri::State<AuthState>` directly — a Tauri command passes `&auth`
//! (its own `State<'_, AuthState>` parameter) and Rust's deref
//! coercion (`State<T>: Deref<Target = T>`) resolves it automatically,
//! the same pattern already used everywhere a `MutexGuard<Connection>`
//! is passed to a function expecting `&Connection`. This keeps the
//! core policy logic trivially unit-testable with a plain
//! `AuthState::new()` — no mock Tauri app/window needed.
#![allow(dead_code)]

use std::sync::Mutex;

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::permission::Module;
use crate::models::user::UserRole;
use crate::repositories::{user_permission_repository, user_repository};

const UNAUTHENTICATED_MESSAGE: &str = "Veuillez vous connecter.";
const FORBIDDEN_MESSAGE: &str = "Vous n'avez pas l'autorisation d'accéder à cette section.";

/// Tauri-managed application state holding the single active session,
/// if any. Analogous to `DbState` — never exposed to the frontend
/// directly, reached only through this module's functions.
pub(crate) struct AuthState {
    current_user_id: Mutex<Option<i64>>,
}

impl AuthState {
    pub(crate) fn new() -> Self {
        Self { current_user_id: Mutex::new(None) }
    }

    /// Only `auth_service::login`/`create_first_admin` (set) and
    /// `auth_service::logout`/this module's own stale-session cleanup
    /// (clear) ever call this.
    pub(crate) fn set_current_user(&self, user_id: Option<i64>) {
        *self.current_user_id.lock().expect("auth session mutex poisoned") = user_id;
    }

    fn current_user_id(&self) -> Option<i64> {
        *self.current_user_id.lock().expect("auth session mutex poisoned")
    }
}

/// The minimal identity a successful authorization check hands back to
/// the calling command — most commands simply discard it (`?;` with no
/// binding); a few user-management commands (self-protection rules)
/// need `id`/`role` to decide things like "is the caller editing their
/// own account."
#[derive(Debug, Clone, Copy)]
pub(crate) struct CurrentUser {
    pub id: i64,
    pub role: UserRole,
}

/// Is *someone* currently logged in, and is that account still active?
/// Every other `require_*` function in this module calls this first.
pub(crate) fn require_authenticated(auth: &AuthState, conn: &Connection) -> Result<CurrentUser, AppError> {
    let user_id = auth.current_user_id().ok_or_else(|| AppError::Unauthenticated(UNAUTHENTICATED_MESSAGE.to_string()))?;

    let Some((role, is_active)) = user_repository::find_role_and_active_by_id(conn, user_id)? else {
        // The session's own user row is gone — cannot happen in normal
        // operation (users are only ever soft-disabled, never deleted),
        // but a stale in-memory id must never be trusted regardless.
        auth.set_current_user(None);
        return Err(AppError::Unauthenticated(UNAUTHENTICATED_MESSAGE.to_string()));
    };

    if !is_active {
        // Deactivated mid-session (by an Admin, in another command) —
        // this is exactly the case the module doc comment above
        // describes: the very next check sees it immediately.
        auth.set_current_user(None);
        return Err(AppError::Unauthenticated(UNAUTHENTICATED_MESSAGE.to_string()));
    }

    Ok(CurrentUser { id: user_id, role })
}

/// ADMIN = full access always, never gated by a permission row (rule:
/// "ADMIN permissions must NOT depend on a permission matrix"). User
/// management commands call this directly — there is no "USERS"
/// module in the customizable matrix at all.
pub(crate) fn require_admin(auth: &AuthState, conn: &Connection) -> Result<CurrentUser, AppError> {
    let current = require_authenticated(auth, conn)?;
    if current.role != UserRole::Admin {
        return Err(AppError::Forbidden(FORBIDDEN_MESSAGE.to_string()));
    }
    Ok(current)
}

/// Read-style access to `module`. An ADMIN always passes unconditionally;
/// an ASSISTANT's `can_view` flag is read fresh from `user_permissions`
/// (absent row = no access, the same "closed by default" posture a
/// missing row implies everywhere else this project uses one).
pub(crate) fn require_view(auth: &AuthState, conn: &Connection, module: Module) -> Result<CurrentUser, AppError> {
    let current = require_authenticated(auth, conn)?;
    if current.role == UserRole::Admin {
        return Ok(current);
    }
    let allowed = user_permission_repository::get_permission_for_module(conn, current.id, module)?.map(|permission| permission.can_view).unwrap_or(false);
    if !allowed {
        return Err(AppError::Forbidden(FORBIDDEN_MESSAGE.to_string()));
    }
    Ok(current)
}

/// Mutation-style access to `module`. Same shape as `require_view`,
/// checking `can_manage` instead — never checked independently of
/// `require_view`'s own semantics, since the service layer already
/// guarantees `can_manage` never persists as `true` while `can_view`
/// is `false` (rule: "MANAGE implies VIEW").
pub(crate) fn require_manage(auth: &AuthState, conn: &Connection, module: Module) -> Result<CurrentUser, AppError> {
    let current = require_authenticated(auth, conn)?;
    if current.role == UserRole::Admin {
        return Ok(current);
    }
    let allowed = user_permission_repository::get_permission_for_module(conn, current.id, module)?.map(|permission| permission.can_manage).unwrap_or(false);
    if !allowed {
        return Err(AppError::Forbidden(FORBIDDEN_MESSAGE.to_string()));
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::permission::ModulePermission;
    use crate::repositories::user_repository::NewUser;
    use crate::repositories::{user_permission_repository, user_repository};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_user(conn: &Connection, username: &str, role: UserRole) -> i64 {
        user_repository::create_user(conn, &NewUser { full_name: "Test".to_string(), username: username.to_string(), password_hash: "hash".to_string(), role }).unwrap().id
    }

    #[test]
    fn require_authenticated_fails_with_no_session() {
        let conn = setup_db();
        let auth = AuthState::new();

        let result = require_authenticated(&auth, &conn);

        assert!(matches!(result, Err(AppError::Unauthenticated(_))));
    }

    #[test]
    fn require_authenticated_succeeds_for_an_active_logged_in_user() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "admin1", UserRole::Admin);
        auth.set_current_user(Some(user_id));

        let current = require_authenticated(&auth, &conn).unwrap();

        assert_eq!(current.id, user_id);
        assert_eq!(current.role, UserRole::Admin);
    }

    #[test]
    fn require_authenticated_fails_and_clears_the_session_for_a_deactivated_user() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "assistant1", UserRole::Assistant);
        user_repository::set_active(&conn, user_id, false).unwrap();
        auth.set_current_user(Some(user_id));

        let result = require_authenticated(&auth, &conn);

        assert!(matches!(result, Err(AppError::Unauthenticated(_))));
        assert!(auth.current_user_id().is_none(), "a deactivated user's stale session id must be cleared, not left dangling");
    }

    #[test]
    fn require_admin_passes_for_an_admin_and_fails_for_an_assistant() {
        let conn = setup_db();
        let admin_auth = AuthState::new();
        admin_auth.set_current_user(Some(create_user(&conn, "admin1", UserRole::Admin)));
        assert!(require_admin(&admin_auth, &conn).is_ok());

        let assistant_auth = AuthState::new();
        assistant_auth.set_current_user(Some(create_user(&conn, "assistant1", UserRole::Assistant)));
        assert!(matches!(require_admin(&assistant_auth, &conn), Err(AppError::Forbidden(_))));
    }

    #[test]
    fn require_view_always_passes_for_admin_with_no_permission_rows() {
        let conn = setup_db();
        let auth = AuthState::new();
        auth.set_current_user(Some(create_user(&conn, "admin1", UserRole::Admin)));

        assert!(require_view(&auth, &conn, Module::Finance).is_ok(), "ADMIN access must never depend on a permission matrix row");
    }

    #[test]
    fn require_view_fails_for_an_assistant_with_no_permission_row() {
        let conn = setup_db();
        let auth = AuthState::new();
        auth.set_current_user(Some(create_user(&conn, "assistant1", UserRole::Assistant)));

        assert!(matches!(require_view(&auth, &conn, Module::Finance), Err(AppError::Forbidden(_))));
    }

    #[test]
    fn require_view_succeeds_when_the_assistant_has_a_view_row() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "assistant1", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: false }]).unwrap();
        auth.set_current_user(Some(user_id));

        assert!(require_view(&auth, &conn, Module::Children).is_ok());
    }

    #[test]
    fn require_manage_fails_when_the_assistant_has_view_but_not_manage() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "assistant1", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: false }]).unwrap();
        auth.set_current_user(Some(user_id));

        assert!(require_view(&auth, &conn, Module::Children).is_ok());
        assert!(matches!(require_manage(&auth, &conn, Module::Children), Err(AppError::Forbidden(_))));
    }

    #[test]
    fn require_manage_succeeds_when_the_assistant_has_a_manage_row() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "assistant1", UserRole::Assistant);
        user_permission_repository::replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Children, can_view: true, can_manage: true }]).unwrap();
        auth.set_current_user(Some(user_id));

        assert!(require_manage(&auth, &conn, Module::Children).is_ok());
    }

    #[test]
    fn a_permission_change_takes_effect_on_the_very_next_check_with_no_stale_cache() {
        let conn = setup_db();
        let auth = AuthState::new();
        let user_id = create_user(&conn, "assistant1", UserRole::Assistant);
        auth.set_current_user(Some(user_id));
        assert!(matches!(require_view(&auth, &conn, Module::Finance), Err(AppError::Forbidden(_))));

        user_permission_repository::replace_permissions_for_user(&conn, user_id, &[ModulePermission { module: Module::Finance, can_view: true, can_manage: false }]).unwrap();

        assert!(require_view(&auth, &conn, Module::Finance).is_ok(), "the same still-logged-in session must see the new permission immediately, without a re-login");
    }
}
