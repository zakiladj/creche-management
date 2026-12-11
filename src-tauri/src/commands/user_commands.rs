use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::permission::{Module, ModulePermission};
use crate::models::user::UserWithPermissions;
use crate::services::audit_service;
use crate::services::user_service::{self, CreateUserInput, ModulePermissionInput, ResetPasswordInput, UpdateUserProfileInput};

use super::child_commands::lock_connection;

fn user_label(user: &UserWithPermissions) -> String {
    user.user.full_name.clone()
}

/// French label for one module's effective access level — used only
/// to build a short, human-readable `details` summary for
/// `PERMISSIONS_UPDATED` audit entries, never shown anywhere else.
fn access_level_label(can_view: bool, can_manage: bool) -> &'static str {
    match (can_view, can_manage) {
        (_, true) => "Gestion",
        (true, false) => "Lecture",
        (false, false) => "Aucun accès",
    }
}

/// French label for a module, for the same `details`-summary purpose
/// as `access_level_label` — deliberately a small, local mapping
/// (not imported from the frontend, which has its own) since this is
/// backend-generated audit text, a different concern from UI display.
fn module_label_fr(module: Module) -> &'static str {
    match module {
        Module::Children => "Enfants",
        Module::Parents => "Parents",
        Module::Employees => "Employés",
        Module::Classes => "Classes",
        Module::Subscriptions => "Abonnements",
        Module::Attendance => "Présences",
        Module::Finance => "Finance",
        Module::Reports => "Rapports",
        Module::Planning => "Planning",
        Module::Notifications => "Notifications",
        Module::Settings => "Paramètres",
    }
}

/// Compares `before`/`after` permission matrices module by module and
/// summarizes only what actually changed — e.g. `"Finance: Aucun accès
/// → Lecture"` — never a full serialized permission object (rule:
/// "do not include a giant serialized permission object"). `None` if
/// nothing actually changed.
fn summarize_permission_changes(before: &[ModulePermission], after: &[ModulePermission]) -> Option<String> {
    let mut changes = Vec::new();
    for after_permission in after {
        let before_permission = before.iter().find(|permission| permission.module == after_permission.module);
        let (before_view, before_manage) = before_permission.map(|permission| (permission.can_view, permission.can_manage)).unwrap_or((false, false));
        if before_view != after_permission.can_view || before_manage != after_permission.can_manage {
            changes.push(format!(
                "{}: {} → {}",
                module_label_fr(after_permission.module),
                access_level_label(before_view, before_manage),
                access_level_label(after_permission.can_view, after_permission.can_manage)
            ));
        }
    }
    if changes.is_empty() { None } else { Some(changes.join("; ")) }
}

/// Every command in this file requires `require_admin` (enforced
/// inside each `user_service` function, not re-checked here) — this
/// whole surface is ADMIN-only, by design (`CLAUDE.md`: "Users
/// management remains Admin-only"). Every *mutating* command here
/// additionally calls `auth::require_admin` once more, directly, only
/// to obtain the `CurrentUser` handle `audit_service::record_event`
/// needs — redundant with the check `user_service` already performs
/// internally, but cheap (the same tiny indexed lookup every other
/// authorization check in this project already does) and avoids
/// changing `user_service.rs`'s existing, already-tested function
/// signatures just to thread an extra value through them.
#[tauri::command]
pub(crate) fn list_users_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Vec<UserWithPermissions>, AppError> {
    let conn = lock_connection(&state)?;
    user_service::list_users(&conn, &auth)
}

#[tauri::command]
pub(crate) fn get_user_command(state: State<'_, DbState>, auth: State<'_, AuthState>, user_id: i64) -> Result<UserWithPermissions, AppError> {
    let conn = lock_connection(&state)?;
    user_service::get_user(&conn, &auth, user_id)
}

/// Backs the Create User form's "pre-fill with the defaults" step —
/// the single canonical source, never duplicated in the frontend.
#[tauri::command]
pub(crate) fn get_default_assistant_permissions_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Vec<ModulePermission>, AppError> {
    let conn = lock_connection(&state)?;
    user_service::get_default_assistant_permissions(&conn, &auth)
}

#[tauri::command]
pub(crate) fn create_user_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CreateUserInput) -> Result<UserWithPermissions, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_admin(&auth, &conn)?;
    let role = input.role.clone();
    let created = user_service::create_user(&conn, &auth, input)?;
    // One action for both roles — `details` carries which role was
    // created ("Rôle: ADMIN" or "Rôle: ASSISTANT") rather than adding
    // two near-duplicate actions for a distinction `module`/`details`
    // already expresses.
    audit_service::record_event(&conn, &current, AuditAction::UserCreated, AuditModule::Users, Some("USER"), Some(created.user.id), Some(user_label(&created)), Some(format!("Rôle: {role}")))?;
    Ok(created)
}

#[tauri::command]
pub(crate) fn update_user_profile_command(state: State<'_, DbState>, auth: State<'_, AuthState>, user_id: i64, input: UpdateUserProfileInput) -> Result<UserWithPermissions, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_admin(&auth, &conn)?;
    let updated = user_service::update_user_profile(&conn, &auth, user_id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::UserUpdated, AuditModule::Users, Some("USER"), Some(updated.user.id), Some(user_label(&updated)), None)?;
    Ok(updated)
}

#[tauri::command]
pub(crate) fn set_user_active_command(state: State<'_, DbState>, auth: State<'_, AuthState>, user_id: i64, is_active: bool) -> Result<UserWithPermissions, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_admin(&auth, &conn)?;
    let updated = user_service::set_user_active(&conn, &auth, user_id, is_active)?;
    let action = if is_active { AuditAction::UserActivated } else { AuditAction::UserDeactivated };
    audit_service::record_event(&conn, &current, action, AuditModule::Users, Some("USER"), Some(updated.user.id), Some(user_label(&updated)), None)?;
    Ok(updated)
}

/// Audits the admin's own action and *who* it targeted — never the
/// old or new password, and never a password hash (rule: "Never
/// audit: old password, new password, password hash").
#[tauri::command]
pub(crate) fn reset_user_password_command(state: State<'_, DbState>, auth: State<'_, AuthState>, user_id: i64, input: ResetPasswordInput) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_admin(&auth, &conn)?;
    user_service::reset_user_password(&conn, &auth, user_id, input)?;
    let target_label = user_service::get_user(&conn, &auth, user_id).ok().map(|user| user_label(&user));
    audit_service::record_event(&conn, &current, AuditAction::PasswordReset, AuditModule::Users, Some("USER"), Some(user_id), target_label, None)?;
    Ok(())
}

#[tauri::command]
pub(crate) fn update_user_permissions_command(state: State<'_, DbState>, auth: State<'_, AuthState>, user_id: i64, permissions: Vec<ModulePermissionInput>) -> Result<UserWithPermissions, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_admin(&auth, &conn)?;
    let before = user_service::get_user(&conn, &auth, user_id).ok().map(|user| user.permissions);
    let updated = user_service::update_user_permissions(&conn, &auth, user_id, permissions)?;
    let details = before.and_then(|before_permissions| summarize_permission_changes(&before_permissions, &updated.permissions));
    audit_service::record_event(&conn, &current, AuditAction::PermissionsUpdated, AuditModule::Users, Some("USER"), Some(updated.user.id), Some(user_label(&updated)), details)?;
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_permission_changes_reports_only_changed_modules() {
        let before = vec![
            ModulePermission { module: Module::Finance, can_view: false, can_manage: false },
            ModulePermission { module: Module::Children, can_view: true, can_manage: true },
        ];
        let after = vec![
            ModulePermission { module: Module::Finance, can_view: true, can_manage: false },
            ModulePermission { module: Module::Children, can_view: true, can_manage: true },
        ];

        let summary = summarize_permission_changes(&before, &after).unwrap();

        assert_eq!(summary, "Finance: Aucun accès → Lecture", "an unchanged module (Children) must not appear in the summary");
    }

    #[test]
    fn summarize_permission_changes_returns_none_when_nothing_changed() {
        let permissions = vec![ModulePermission { module: Module::Children, can_view: true, can_manage: true }];

        let summary = summarize_permission_changes(&permissions, &permissions);

        assert!(summary.is_none());
    }

    #[test]
    fn summarize_permission_changes_reports_multiple_modules() {
        let before = vec![
            ModulePermission { module: Module::Finance, can_view: false, can_manage: false },
            ModulePermission { module: Module::Parents, can_view: true, can_manage: true },
        ];
        let after = vec![
            ModulePermission { module: Module::Finance, can_view: true, can_manage: true },
            ModulePermission { module: Module::Parents, can_view: false, can_manage: false },
        ];

        let summary = summarize_permission_changes(&before, &after).unwrap();

        assert!(summary.contains("Finance: Aucun accès → Gestion"));
        assert!(summary.contains("Parents: Gestion → Aucun accès"));
    }

    #[test]
    fn access_level_label_matches_each_combination() {
        assert_eq!(access_level_label(false, false), "Aucun accès");
        assert_eq!(access_level_label(true, false), "Lecture");
        assert_eq!(access_level_label(true, true), "Gestion");
    }
}
