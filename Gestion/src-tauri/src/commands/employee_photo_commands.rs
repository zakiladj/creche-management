use tauri::{AppHandle, State};

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::employee::Employee;
use crate::models::permission::Module;
use crate::services::employee_photo_service;

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Imports and permanently attaches a photo to an existing employee.
/// `source_path` must be a path the user picked via the native file
/// dialog on the frontend — the frontend never chooses the destination
/// path; that is always derived from `employee_id` inside
/// `employee_photo_service`. Mirrors `import_child_photo` exactly.
#[tauri::command]
pub(crate) fn import_employee_photo_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
    source_path: String,
) -> Result<Employee, AppError> {
    let media_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Employees)?;
    employee_photo_service::import_employee_photo(&conn, &media_root, employee_id, &source_path)
}

/// Returns the already-saved profile photo belonging to `employee_id`,
/// or `None` if that employee has no photo. Employee-scoped and
/// path-free from the frontend's point of view — mirrors
/// `get_child_photo_preview`. Picking/decoding a *new*, not-yet-saved
/// image for preview reuses the existing, already-generic
/// `read_image_preview` command (`photo_commands.rs`) directly — no new
/// command was needed for that half of the flow.
#[tauri::command]
pub(crate) fn get_employee_photo_preview_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
) -> Result<Option<String>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Employees)?;
    employee_photo_service::get_employee_photo_preview(&conn, employee_id)
}
