use tauri::{AppHandle, State};

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::child::Child;
use crate::models::permission::Module;
use crate::services::photo_service;

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Imports and permanently attaches a photo to an existing child. `source_path`
/// must be a path the user picked via the native file dialog on the frontend —
/// the frontend never chooses the destination path; that is always derived
/// from `child_id` inside `photo_service`. The source image is decoded,
/// resized, and re-encoded as JPEG before being written to disk; nothing is
/// ever stored as a SQLite BLOB or base64 column.
#[tauri::command]
pub(crate) fn import_child_photo(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
    source_path: String,
) -> Result<Child, AppError> {
    let media_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Children)?;
    photo_service::import_child_photo(&conn, &media_root, child_id, &source_path)
}

/// Returns a small, ephemeral base64 `data:` URL for previewing a picked
/// image before it is attached to any child. Does not touch the database
/// and does not write anything to disk; the returned string is meant to be
/// held only in transient UI state, never persisted. Not tied to any one
/// module (Children/Employees/Settings logos all reuse this same preview
/// step) — gated on `require_authenticated` only, since the real
/// protection is at the point of actually saving the result
/// (`import_child_photo`/`import_employee_photo_command`/
/// `import_creche_logo_command`, each gated on its own module's MANAGE).
#[tauri::command]
pub(crate) fn read_image_preview(state: State<'_, DbState>, auth: State<'_, AuthState>, source_path: String) -> Result<String, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_authenticated(&auth, &conn)?;
    photo_service::read_image_preview(&source_path)
}

/// Returns the already-saved profile photo belonging to `child_id`, or
/// `None` if that child has no photo. Deliberately child-scoped and
/// path-free from the frontend's point of view — this is not a generic
/// "read any file" command, it can only ever return the one photo already
/// recorded for that specific child in SQLite.
#[tauri::command]
pub(crate) fn get_child_photo_preview(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<Option<String>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    photo_service::get_child_photo_preview(&conn, child_id)
}
