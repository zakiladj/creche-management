use std::path::PathBuf;
use std::sync::MutexGuard;

use rusqlite::Connection;
use tauri::{AppHandle, Manager, State};

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::child::Child;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::child_service::{self, CreateChildInput, ListChildrenInput, UpdateChildInput};

fn child_label(child: &Child) -> String {
    format!("{} {}", child.first_name, child.last_name)
}

/// Locks the shared connection, turning a poisoned mutex (only possible if
/// a previous command panicked while holding it) into a frontend-safe error
/// instead of propagating a panic. `pub(crate)` so `photo_commands`/
/// `certificate_commands` (which need the same connection) can reuse it
/// instead of duplicating it.
pub(crate) fn lock_connection<'s>(state: &'s State<'_, DbState>) -> Result<MutexGuard<'s, Connection>, AppError> {
    state
        .0
        .lock()
        .map_err(|_| AppError::Database("the database connection is unavailable".to_string()))
}

/// Resolves the same app-local data directory the database lives under.
/// `pub(crate)` so `photo_commands`/`certificate_commands` (which store
/// files alongside it, in `media/`/`documents/` subfolders) share one
/// implementation instead of duplicating it.
pub(crate) fn resolve_app_local_data_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_local_data_dir()
        .map_err(|err| AppError::Database(format!("could not resolve the application data directory: {err}")))
}

#[tauri::command]
pub(crate) fn create_child(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateChildInput,
) -> Result<Child, AppError> {
    let mut conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Children)?;
    let child = child_service::create_child(&mut conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(child.id), Some(child_label(&child)), None)?;
    Ok(child)
}

#[tauri::command]
pub(crate) fn get_child(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Child, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    child_service::get_child(&conn, id)
}

#[tauri::command]
pub(crate) fn list_children(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListChildrenInput,
) -> Result<PagedResult<Child>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    child_service::list_children(&conn, input)
}

#[tauri::command]
pub(crate) fn update_child(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateChildInput,
) -> Result<Child, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Children)?;
    let child = child_service::update_child(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Children, Some("CHILD"), Some(child.id), Some(child_label(&child)), None)?;
    Ok(child)
}

#[tauri::command]
pub(crate) fn archive_child(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Child, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Children)?;
    let child = child_service::archive_child(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Deactivate, AuditModule::Children, Some("CHILD"), Some(child.id), Some(child_label(&child)), None)?;
    Ok(child)
}

#[tauri::command]
pub(crate) fn assign_child_to_class(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
    class_id: i64,
) -> Result<Child, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Children)?;
    let child = child_service::assign_child_to_class(&conn, child_id, class_id)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Children, Some("CHILD"), Some(child.id), Some(child_label(&child)), Some("Classe assignée".to_string()))?;
    Ok(child)
}

#[tauri::command]
pub(crate) fn remove_child_from_class(state: State<'_, DbState>, auth: State<'_, AuthState>, child_id: i64) -> Result<Child, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Children)?;
    let child = child_service::remove_child_from_class(&conn, child_id)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Children, Some("CHILD"), Some(child.id), Some(child_label(&child)), Some("Classe retirée".to_string()))?;
    Ok(child)
}

#[tauri::command]
pub(crate) fn list_children_by_class(state: State<'_, DbState>, auth: State<'_, AuthState>, class_id: i64) -> Result<Vec<Child>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    child_service::list_children_by_class(&conn, class_id)
}
