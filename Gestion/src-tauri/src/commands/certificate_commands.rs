use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::child::Child;
use crate::models::permission::Module;
use crate::services::certificate_service;

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Imports and permanently attaches a medical certificate PDF to an
/// existing child. `source_path` must be a path the user picked via the
/// native file dialog on the frontend — the frontend never chooses the
/// destination path; that is always derived from `child_id` inside
/// `certificate_service`. The source file is validated (PDF signature,
/// size) and copied to disk; nothing is ever stored as a SQLite BLOB or
/// base64 column.
#[tauri::command]
pub(crate) fn import_child_medical_certificate(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
    source_path: String,
) -> Result<Child, AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Children)?;
    certificate_service::import_child_medical_certificate(&conn, &documents_root, child_id, &source_path)
}

/// Opens `child_id`'s saved medical certificate with the operating
/// system's default PDF viewer. Deliberately child-scoped: the frontend
/// only ever supplies a `child_id`, never a path — the actual file
/// location is always resolved from SQLite, server-side. This is not a
/// generic "open any file" command.
#[tauri::command]
pub(crate) fn open_child_medical_certificate(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let absolute_path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        certificate_service::resolve_child_certificate_path(&conn, &documents_root, child_id)?
    };

    app.opener()
        .open_path(absolute_path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| {
            eprintln!("[certificate] failed to open certificate for child {child_id}: {err}");
            AppError::Database("could not open the certificate".to_string())
        })
}
