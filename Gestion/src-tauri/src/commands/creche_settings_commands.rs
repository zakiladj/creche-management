use tauri::{AppHandle, State};

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::creche_settings::CrecheSettings;
use crate::models::permission::Module;
use crate::services::audit_service;
use crate::services::creche_settings_service::{self, SaveCrecheSettingsInput};

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Fetches the singleton crèche settings row, or `None` if it has never
/// been saved yet — the Settings page's "View current information"
/// state, not an error.
#[tauri::command]
pub(crate) fn get_creche_settings_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Option<CrecheSettings>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Settings)?;
    creche_settings_service::get_creche_settings(&conn)
}

/// Validates and saves the crèche's general information — inserts the
/// singleton row on the very first save, overwrites it on every
/// subsequent one. `logo_path` is never part of this input; see
/// `import_creche_logo_command`.
#[tauri::command]
pub(crate) fn save_creche_settings_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: SaveCrecheSettingsInput,
) -> Result<CrecheSettings, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Settings)?;
    let settings = creche_settings_service::save_creche_settings(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::SettingsUpdated, AuditModule::Settings, Some("CRECHE_SETTINGS"), None, Some(settings.name.clone()), None)?;
    Ok(settings)
}

/// Imports and permanently attaches a logo to the (already-saved)
/// crèche settings. `source_path` must be a path the user picked via
/// the native file dialog on the frontend — the frontend never chooses
/// the destination path; that is always derived server-side. Mirrors
/// `import_employee_photo_command` exactly.
#[tauri::command]
pub(crate) fn import_creche_logo_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    source_path: String,
) -> Result<CrecheSettings, AppError> {
    let media_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Settings)?;
    creche_settings_service::import_creche_logo(&conn, &media_root, &source_path)
}

/// Returns the already-saved logo as a base64 `data:` URL, or `None` if
/// there is no settings row yet or it has no logo. Picking/decoding a
/// *new*, not-yet-saved image for preview reuses the existing,
/// already-generic `read_image_preview` command (`photo_commands.rs`)
/// directly — no new command was needed for that half of the flow,
/// same precedent `employee_photo_commands.rs` already established.
#[tauri::command]
pub(crate) fn get_creche_logo_preview_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Option<String>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Settings)?;
    creche_settings_service::get_creche_logo_preview(&conn)
}
