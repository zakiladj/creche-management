use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::class::ClassWithStats;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::class_service::{self, CreateClassInput, ListClassesInput, UpdateClassInput};

use super::child_commands::lock_connection;

#[tauri::command]
pub(crate) fn create_class_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateClassInput,
) -> Result<ClassWithStats, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Classes)?;
    let class = class_service::create_class(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Classes, Some("CLASS"), Some(class.class.id), Some(class.class.name.clone()), None)?;
    Ok(class)
}

#[tauri::command]
pub(crate) fn get_class_by_id_command(state: State<'_, DbState>, auth: State<'_, AuthState>, class_id: i64) -> Result<ClassWithStats, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Classes)?;
    class_service::get_class_by_id(&conn, class_id)
}

#[tauri::command]
pub(crate) fn list_classes_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListClassesInput,
) -> Result<PagedResult<ClassWithStats>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Classes)?;
    class_service::list_classes(&conn, input)
}

#[tauri::command]
pub(crate) fn update_class_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateClassInput,
) -> Result<ClassWithStats, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Classes)?;
    let class = class_service::update_class(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Classes, Some("CLASS"), Some(class.class.id), Some(class.class.name.clone()), None)?;
    Ok(class)
}

#[tauri::command]
pub(crate) fn delete_class_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Classes)?;
    let label = class_service::get_class_by_id(&conn, id).ok().map(|class| class.class.name);
    class_service::delete_class(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Delete, AuditModule::Classes, Some("CLASS"), Some(id), label, None)?;
    Ok(())
}
