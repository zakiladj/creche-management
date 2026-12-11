use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::child_parent::ChildParent;
use crate::models::permission::Module;
use crate::services::audit_service;
use crate::services::child_parent_service::{self, AddParentToChildInput};
use crate::services::child_service;
use crate::services::parent_service;

use super::child_commands::lock_connection;

/// Best-effort label combining the child's and parent's names — "où
/// meaningful" per this phase's own instruction, built from two cheap,
/// already-existing lookups (never a new query path) rather than left
/// as a bare pair of ids.
fn child_parent_label(conn: &rusqlite::Connection, child_id: i64, parent_id: i64) -> Option<String> {
    let child = child_service::get_child(conn, child_id).ok()?;
    let parent = parent_service::get_parent_by_id(conn, parent_id).ok()?;
    Some(format!("{} {} — {} {}", child.first_name, child.last_name, parent.first_name, parent.last_name))
}

#[tauri::command]
pub(crate) fn add_parent_to_child_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: AddParentToChildInput,
) -> Result<ChildParent, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Parents)?;
    let label = child_parent_label(&conn, input.child_id, input.parent_id);
    let relation = input.relation.clone();
    let link = child_parent_service::add_parent_to_child(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Parents, Some("CHILD_PARENT"), Some(link.id), label, Some(relation))?;
    Ok(link)
}

#[tauri::command]
pub(crate) fn get_child_parents_command(state: State<'_, DbState>, auth: State<'_, AuthState>, child_id: i64) -> Result<Vec<ChildParent>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    child_parent_service::get_child_parents(&conn, child_id)
}

#[tauri::command]
pub(crate) fn get_parent_children_command(state: State<'_, DbState>, auth: State<'_, AuthState>, parent_id: i64) -> Result<Vec<ChildParent>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    child_parent_service::get_parent_children(&conn, parent_id)
}

/// Removes only the `child_parents` link record. Never deletes the child,
/// the parent, or the parent's documents — `child_parent_service::remove_parent_from_child`
/// (and, one layer further down, `child_parent_repository::remove_parent_from_child`)
/// already guarantees this structurally; this command adds nothing
/// beyond the usual `lock_connection` + service call.
#[tauri::command]
pub(crate) fn remove_parent_from_child_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_parent_id: i64,
) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Parents)?;
    child_parent_service::remove_parent_from_child(&conn, child_parent_id)?;
    // No pre-delete lookup exists for a single `child_parents` row
    // (only `get_child_parents`/`get_parent_children`, scoped to a
    // whole child/parent) — a minimal, id-only entry is still
    // recorded rather than skipping audit for this action entirely.
    audit_service::record_event(&conn, &current, AuditAction::Delete, AuditModule::Parents, Some("CHILD_PARENT"), Some(child_parent_id), None, None)?;
    Ok(())
}
