//! User management service (Phase 16.1) — every function here starts
//! with `auth::require_admin`, so an `ASSISTANT` can never reach any
//! of this (self-protection rules: "Assistant cannot manage users /
//! create Admins / edit permissions / reset Admin passwords" are all
//! satisfied by this one gate, not by scattered per-function checks).
//! There is deliberately no "change role" command: a user's role is
//! fixed at creation. This closes off an entire class of self
//! -lockout/privilege-escalation edge cases (e.g. "an Admin demotes
//! themselves") for a capability nothing in this phase's brief asked
//! for — if role changes are ever needed, that is a new, deliberately
//! -scoped future decision, not a default.

use rusqlite::Connection;

use crate::auth::{self, AuthState};
use crate::error::AppError;
use crate::models::permission::{default_assistant_permissions, with_every_module, Module, ModulePermission};
use crate::models::user::{User, UserRole, UserWithPermissions};
use crate::repositories::{user_permission_repository, user_repository};
use crate::services::auth_service;

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} est requis.")));
    }
    Ok(trimmed.to_string())
}

fn parse_role(value: &str) -> Result<UserRole, AppError> {
    UserRole::parse(value.trim()).map_err(AppError::Validation)
}

/// Raw permission input as it arrives over IPC (a plain string module
/// name, same "parse at the service boundary" convention every other
/// enum-bearing input in this project follows — e.g.
/// `NotificationType::parse`).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ModulePermissionInput {
    pub module: String,
    pub can_view: bool,
    pub can_manage: bool,
}

/// Parses and normalizes a raw permission list: unknown module names
/// are rejected, a duplicate module in the same payload is rejected
/// (the matrix has at most one row per module — the same invariant
/// `idx_user_permissions_user_module` enforces at the database level),
/// and `can_manage: true` with `can_view: false` is corrected to
/// `can_view: true` rather than silently persisted invalid (rule:
/// "MANAGE implies VIEW... the system must never persist VIEW=false/
/// MANAGE=true... never rely on frontend validation alone"). A module
/// omitted from the payload simply has no row — equivalent to
/// VIEW=false/MANAGE=false.
fn normalize_permissions(raw: Vec<ModulePermissionInput>) -> Result<Vec<ModulePermission>, AppError> {
    let mut seen = std::collections::HashSet::new();
    let mut normalized = Vec::with_capacity(raw.len());

    for entry in raw {
        let module = Module::parse(entry.module.trim()).map_err(AppError::Validation)?;
        if !seen.insert(module) {
            return Err(AppError::Validation(format!("le module {} est dupliqué dans la matrice de permissions", module.as_str())));
        }
        let can_view = entry.can_view || entry.can_manage;
        normalized.push(ModulePermission { module, can_view, can_manage: entry.can_manage });
    }

    Ok(normalized)
}

fn load_user_with_permissions(conn: &Connection, user: User) -> Result<UserWithPermissions, AppError> {
    let permissions = match user.role {
        UserRole::Admin => Vec::new(),
        UserRole::Assistant => with_every_module(user_permission_repository::get_permissions_for_user(conn, user.id)?),
    };
    Ok(UserWithPermissions { user, permissions })
}

pub(crate) fn list_users(conn: &Connection, auth: &AuthState) -> Result<Vec<UserWithPermissions>, AppError> {
    auth::require_admin(auth, conn)?;
    user_repository::list_users(conn)?.into_iter().map(|user| load_user_with_permissions(conn, user)).collect()
}

pub(crate) fn get_user(conn: &Connection, auth: &AuthState, user_id: i64) -> Result<UserWithPermissions, AppError> {
    auth::require_admin(auth, conn)?;
    let user = user_repository::get_user_by_id(conn, user_id)?.ok_or_else(|| AppError::NotFound(format!("user {user_id} not found")))?;
    load_user_with_permissions(conn, user)
}

/// The Create User UI's own "pre-fill the matrix with the defaults"
/// request — reads the one canonical source (rule: "single default
/// permissions source"), never duplicated as a separate frontend list.
pub(crate) fn get_default_assistant_permissions(conn: &Connection, auth: &AuthState) -> Result<Vec<ModulePermission>, AppError> {
    auth::require_admin(auth, conn)?;
    Ok(default_assistant_permissions())
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct CreateUserInput {
    pub full_name: String,
    pub username: String,
    pub password: String,
    pub confirm_password: String,
    pub role: String,
    /// Only meaningful when `role` is `ASSISTANT`; `None` defaults to
    /// `default_assistant_permissions()`. Always ignored for `ADMIN`
    /// (an Admin never has permission rows, regardless of what a
    /// malformed/malicious request sends here).
    pub permissions: Option<Vec<ModulePermissionInput>>,
}

pub(crate) fn create_user(conn: &Connection, auth: &AuthState, input: CreateUserInput) -> Result<UserWithPermissions, AppError> {
    auth::require_admin(auth, conn)?;

    let full_name = require_non_empty("Le nom complet", &input.full_name)?;
    let username = require_non_empty("Le nom d'utilisateur", &input.username)?;
    let role = parse_role(&input.role)?;
    auth_service::validate_password(&input.password)?;
    if input.password != input.confirm_password {
        return Err(AppError::Validation("Les mots de passe ne correspondent pas.".to_string()));
    }
    if user_repository::username_exists(conn, &username, None)? {
        return Err(AppError::Validation("Ce nom d'utilisateur est déjà utilisé.".to_string()));
    }

    let password_hash = auth_service::hash_password(&input.password)?;
    let user = user_repository::create_user(conn, &user_repository::NewUser { full_name, username, password_hash, role })?;

    if role == UserRole::Assistant {
        let permissions = match input.permissions {
            Some(raw) => normalize_permissions(raw)?,
            None => default_assistant_permissions(),
        };
        user_permission_repository::replace_permissions_for_user(conn, user.id, &permissions)?;
    }

    load_user_with_permissions(conn, user)
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct UpdateUserProfileInput {
    pub full_name: String,
    pub username: String,
}

pub(crate) fn update_user_profile(conn: &Connection, auth: &AuthState, user_id: i64, input: UpdateUserProfileInput) -> Result<UserWithPermissions, AppError> {
    auth::require_admin(auth, conn)?;

    let full_name = require_non_empty("Le nom complet", &input.full_name)?;
    let username = require_non_empty("Le nom d'utilisateur", &input.username)?;
    if user_repository::username_exists(conn, &username, Some(user_id))? {
        return Err(AppError::Validation("Ce nom d'utilisateur est déjà utilisé.".to_string()));
    }

    let user = user_repository::update_profile(conn, user_id, &full_name, &username)?.ok_or_else(|| AppError::NotFound(format!("user {user_id} not found")))?;
    load_user_with_permissions(conn, user)
}

/// Enforces the "last active Admin cannot be disabled" rule — counted
/// fresh against the database on every call, never against a cached
/// figure, since this is exactly the invariant that must never be
/// allowed to drift. Reactivating a user (`is_active: true`) is always
/// allowed; only a transition *into* `false` is checked.
pub(crate) fn set_user_active(conn: &Connection, auth: &AuthState, user_id: i64, is_active: bool) -> Result<UserWithPermissions, AppError> {
    auth::require_admin(auth, conn)?;

    if !is_active {
        let target = user_repository::get_user_by_id(conn, user_id)?.ok_or_else(|| AppError::NotFound(format!("user {user_id} not found")))?;
        if target.role == UserRole::Admin && target.is_active && user_repository::count_active_admins(conn)? <= 1 {
            return Err(AppError::Validation("Impossible de désactiver le dernier administrateur actif.".to_string()));
        }
    }

    let user = user_repository::set_active(conn, user_id, is_active)?.ok_or_else(|| AppError::NotFound(format!("user {user_id} not found")))?;
    load_user_with_permissions(conn, user)
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct ResetPasswordInput {
    pub new_password: String,
    pub confirm_password: String,
}

/// Replaces `user_id`'s password hash. Does not reveal the old
/// password (there is no code path that could — only a hash is ever
/// stored). The target's *current* session, if any, is intentionally
/// left alone: a reset does not forcibly log out a live session in
/// this single-session-per-process design, since the next
/// authorization-sensitive action for that account would need the
/// *old* in-memory session slot to still be theirs, which — because
/// this app supports exactly one active login per running instance —
/// only happens if the Admin resetting the password and the affected
/// user are the same running process's one session, i.e. an Admin
/// resetting their own password, which legitimately should not log
/// them out mid-task. A different, currently-logged-in user's
/// password can only be reset from a *different* process/session, and
/// their own session there is for *their own* account, unaffected by
/// this call.
pub(crate) fn reset_user_password(conn: &Connection, auth: &AuthState, user_id: i64, input: ResetPasswordInput) -> Result<(), AppError> {
    auth::require_admin(auth, conn)?;

    auth_service::validate_password(&input.new_password)?;
    if input.new_password != input.confirm_password {
        return Err(AppError::Validation("Les mots de passe ne correspondent pas.".to_string()));
    }

    let password_hash = auth_service::hash_password(&input.new_password)?;
    let changed = user_repository::update_password_hash(conn, user_id, &password_hash)?;
    if !changed {
        return Err(AppError::NotFound(format!("user {user_id} not found")));
    }
    Ok(())
}

/// Replaces an Assistant's entire permission matrix. Rejects outright
/// if the target is an `ADMIN` (rule: Admin access is never
/// represented as customizable rows at all — there is nothing to
/// edit).
pub(crate) fn update_user_permissions(conn: &Connection, auth: &AuthState, user_id: i64, raw_permissions: Vec<ModulePermissionInput>) -> Result<UserWithPermissions, AppError> {
    auth::require_admin(auth, conn)?;

    let target = user_repository::get_user_by_id(conn, user_id)?.ok_or_else(|| AppError::NotFound(format!("user {user_id} not found")))?;
    if target.role == UserRole::Admin {
        return Err(AppError::Validation("Un administrateur a toujours un accès complet ; ses permissions ne sont pas personnalisables.".to_string()));
    }

    let permissions = normalize_permissions(raw_permissions)?;
    user_permission_repository::replace_permissions_for_user(conn, user_id, &permissions)?;
    load_user_with_permissions(conn, user_repository::get_user_by_id(conn, user_id)?.expect("user just fetched above"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn login_as_new_admin(conn: &Connection, auth: &AuthState, username: &str) -> i64 {
        auth_service::create_first_admin(conn, auth, auth_service::CreateFirstAdminInput { full_name: "Admin".to_string(), username: username.to_string(), password: "password123".to_string(), confirm_password: "password123".to_string() }).unwrap().id
    }

    fn create_user_input(username: &str, role: &str) -> CreateUserInput {
        CreateUserInput { full_name: "Sara Ben".to_string(), username: username.to_string(), password: "password123".to_string(), confirm_password: "password123".to_string(), role: role.to_string(), permissions: None }
    }

    #[test]
    fn admin_can_create_another_admin() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");

        let created = create_user(&conn, &auth, create_user_input("admin2", "ADMIN")).unwrap();

        assert_eq!(created.user.role, UserRole::Admin);
        assert!(created.permissions.is_empty());
    }

    #[test]
    fn admin_can_create_an_assistant_with_default_permissions() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");

        let created = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        let children = created.permissions.iter().find(|p| p.module == Module::Children).unwrap();
        assert!(children.can_view && children.can_manage);
        let finance = created.permissions.iter().find(|p| p.module == Module::Finance).unwrap();
        assert!(!finance.can_view && !finance.can_manage);
    }

    #[test]
    fn assistant_cannot_create_users() {
        let conn = setup_db();
        let setup_auth = AuthState::new();
        login_as_new_admin(&conn, &setup_auth, "admin1");
        let assistant = create_user(&conn, &setup_auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        let assistant_auth = AuthState::new();
        assistant_auth.set_current_user(Some(assistant.user.id));

        let result = create_user(&conn, &assistant_auth, create_user_input("assistant2", "ASSISTANT"));
        assert!(matches!(result, Err(AppError::Forbidden(_))));
    }

    #[test]
    fn create_user_rejects_a_duplicate_username() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");

        let result = create_user(&conn, &auth, create_user_input("admin1", "ASSISTANT"));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn admin_can_edit_assistant_permissions() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let assistant = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        let updated = update_user_permissions(&conn, &auth, assistant.user.id, vec![ModulePermissionInput { module: "FINANCE".to_string(), can_view: true, can_manage: false }]).unwrap();

        assert_eq!(updated.permissions.len(), 11, "the matrix always reports all 11 modules, omitted ones defaulted to VIEW=false/MANAGE=false");
        let finance = updated.permissions.iter().find(|p| p.module == Module::Finance).unwrap();
        assert!(finance.can_view);
        assert!(!finance.can_manage);
    }

    #[test]
    fn manage_true_forces_view_true_even_if_the_request_sent_view_false() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let assistant = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        let updated = update_user_permissions(&conn, &auth, assistant.user.id, vec![ModulePermissionInput { module: "FINANCE".to_string(), can_view: false, can_manage: true }]).unwrap();

        let finance = updated.permissions.iter().find(|p| p.module == Module::Finance).unwrap();
        assert!(finance.can_view, "the invalid VIEW=false/MANAGE=true combination must never persist — backend corrects it");
        assert!(finance.can_manage);
    }

    #[test]
    fn removing_view_removes_manage_implicitly_by_omitting_the_module_entirely() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let assistant = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();
        update_user_permissions(&conn, &auth, assistant.user.id, vec![ModulePermissionInput { module: "FINANCE".to_string(), can_view: true, can_manage: true }]).unwrap();

        let updated = update_user_permissions(&conn, &auth, assistant.user.id, vec![]).unwrap();

        let finance = updated.permissions.iter().find(|p| p.module == Module::Finance).unwrap();
        assert!(!finance.can_view && !finance.can_manage, "omitting the module from the save must reset it to no access");
    }

    #[test]
    fn two_assistants_can_have_different_permission_profiles() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let a = create_user(&conn, &auth, create_user_input("assistant_a", "ASSISTANT")).unwrap();
        let b = create_user(&conn, &auth, create_user_input("assistant_b", "ASSISTANT")).unwrap();

        update_user_permissions(&conn, &auth, a.user.id, vec![]).unwrap();
        let updated_b = update_user_permissions(&conn, &auth, b.user.id, vec![ModulePermissionInput { module: "FINANCE".to_string(), can_view: true, can_manage: true }]).unwrap();

        assert!(updated_b.permissions.iter().any(|p| p.module == Module::Finance && p.can_manage));
        let fetched_a = get_user(&conn, &auth, a.user.id).unwrap();
        let a_finance = fetched_a.permissions.iter().find(|p| p.module == Module::Finance).unwrap();
        assert!(!a_finance.can_view && !a_finance.can_manage, "two Assistants must be able to diverge independently on the same module");
    }

    #[test]
    fn update_user_permissions_rejects_targeting_an_admin() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let other_admin = create_user(&conn, &auth, create_user_input("admin2", "ADMIN")).unwrap();

        let result = update_user_permissions(&conn, &auth, other_admin.user.id, vec![ModulePermissionInput { module: "FINANCE".to_string(), can_view: true, can_manage: true }]);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn admin_can_reset_a_users_password() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let assistant = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        reset_user_password(&conn, &auth, assistant.user.id, ResetPasswordInput { new_password: "newpassword123".to_string(), confirm_password: "newpassword123".to_string() }).unwrap();

        let login_auth = AuthState::new();
        let session = auth_service::login(&conn, &login_auth, auth_service::LoginInput { username: "assistant1".to_string(), password: "newpassword123".to_string() });
        assert!(session.is_ok());
    }

    #[test]
    fn admin_can_disable_another_user() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let assistant = create_user(&conn, &auth, create_user_input("assistant1", "ASSISTANT")).unwrap();

        let updated = set_user_active(&conn, &auth, assistant.user.id, false).unwrap();

        assert!(!updated.user.is_active);
    }

    #[test]
    fn last_active_admin_cannot_be_disabled() {
        let conn = setup_db();
        let auth = AuthState::new();
        let admin_id = login_as_new_admin(&conn, &auth, "admin1");

        let result = set_user_active(&conn, &auth, admin_id, false);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn one_of_two_active_admins_can_disable_the_other() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");
        let second_admin = create_user(&conn, &auth, create_user_input("admin2", "ADMIN")).unwrap();

        let updated = set_user_active(&conn, &auth, second_admin.user.id, false).unwrap();

        assert!(!updated.user.is_active);
    }

    #[test]
    fn disabling_an_admin_down_to_the_last_one_then_blocks_disabling_that_last_one() {
        let conn = setup_db();
        let auth = AuthState::new();
        let first_admin_id = login_as_new_admin(&conn, &auth, "admin1");
        let second_admin = create_user(&conn, &auth, create_user_input("admin2", "ADMIN")).unwrap();
        set_user_active(&conn, &auth, second_admin.user.id, false).unwrap();

        let result = set_user_active(&conn, &auth, first_admin_id, false);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_default_assistant_permissions_matches_the_canonical_defaults() {
        let conn = setup_db();
        let auth = AuthState::new();
        login_as_new_admin(&conn, &auth, "admin1");

        let defaults = get_default_assistant_permissions(&conn, &auth).unwrap();

        assert_eq!(defaults.len(), default_assistant_permissions().len());
    }

    #[test]
    fn normalize_permissions_rejects_a_duplicate_module() {
        let result = normalize_permissions(vec![
            ModulePermissionInput { module: "FINANCE".to_string(), can_view: true, can_manage: false },
            ModulePermissionInput { module: "FINANCE".to_string(), can_view: false, can_manage: false },
        ]);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }
}
