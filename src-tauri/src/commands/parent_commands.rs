use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::parent::Parent;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::parent_service::{self, CreateParentInput, ListParentsInput, UpdateParentInput};

use super::child_commands::lock_connection;

fn parent_label(parent: &Parent) -> String {
    format!("{} {}", parent.first_name, parent.last_name)
}

#[tauri::command]
pub(crate) fn create_parent_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateParentInput,
) -> Result<Parent, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Parents)?;
    let parent = parent_service::create_parent(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Parents, Some("PARENT"), Some(parent.id), Some(parent_label(&parent)), None)?;
    Ok(parent)
}

#[tauri::command]
pub(crate) fn get_parent_by_id_command(state: State<'_, DbState>, auth: State<'_, AuthState>, parent_id: i64) -> Result<Parent, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    parent_service::get_parent_by_id(&conn, parent_id)
}

#[tauri::command]
pub(crate) fn list_parents_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListParentsInput,
) -> Result<PagedResult<Parent>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    parent_service::list_parents(&conn, input)
}

#[tauri::command]
pub(crate) fn update_parent_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateParentInput,
) -> Result<Parent, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Parents)?;
    let parent = parent_service::update_parent(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Parents, Some("PARENT"), Some(parent.id), Some(parent_label(&parent)), None)?;
    Ok(parent)
}

#[tauri::command]
pub(crate) fn delete_parent_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Parents)?;
    // Fetched *before* deleting — a hard delete leaves nothing to read
    // afterward, so this is the only moment a human-readable label is
    // available at all for this entry.
    let label = parent_service::get_parent_by_id(&conn, id).ok().map(|parent| parent_label(&parent));
    parent_service::delete_parent(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Delete, AuditModule::Parents, Some("PARENT"), Some(id), label, None)?;
    Ok(())
}
