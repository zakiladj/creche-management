use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::permission::Module;
use crate::models::schedule_entry::{ScheduleEntry, ScheduleEntryRow};
use crate::services::audit_service;
use crate::services::schedule_entry_service::{self, CreateScheduleEntryInput, ListScheduleEntriesInput, UpdateScheduleEntryInput};

use super::child_commands::lock_connection;

fn schedule_entry_label(entry: &ScheduleEntry) -> String {
    format!("{} ({} {}–{})", entry.activity_name, entry.schedule_date, entry.start_time, entry.end_time)
}

/// Keeps the API small, per this phase's own explicit instruction — 4
/// commands cover view/filter/create/edit/delete. A dedicated
/// "get one entry" command was deliberately not added: the Edit
/// dialog reuses the row already loaded by `list_schedule_entries_command`
/// for the selected week, so a second round trip would have no caller.
#[tauri::command]
pub(crate) fn create_schedule_entry_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CreateScheduleEntryInput) -> Result<ScheduleEntry, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Planning)?;
    let entry = schedule_entry_service::create_schedule_entry(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::PlanningCreated, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(entry.id), Some(schedule_entry_label(&entry)), None)?;
    Ok(entry)
}

#[tauri::command]
pub(crate) fn update_schedule_entry_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64, input: UpdateScheduleEntryInput) -> Result<ScheduleEntry, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Planning)?;
    let entry = schedule_entry_service::update_schedule_entry(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::PlanningUpdated, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(entry.id), Some(schedule_entry_label(&entry)), None)?;
    Ok(entry)
}

#[tauri::command]
pub(crate) fn delete_schedule_entry_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Planning)?;
    let label = schedule_entry_service::get_schedule_entry(&conn, id)?.map(|entry| schedule_entry_label(&entry));
    schedule_entry_service::delete_schedule_entry(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::PlanningDeleted, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(id), label, None)?;
    Ok(())
}

/// Read-only. Backs the weekly view's own grid — always scoped to one
/// selected week (`date_from`/`date_to`), optionally narrowed by
/// class/employee.
#[tauri::command]
pub(crate) fn list_schedule_entries_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListScheduleEntriesInput) -> Result<Vec<ScheduleEntryRow>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Planning)?;
    schedule_entry_service::list_schedule_entries(&conn, input)
}
