use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::parent_document::ParentDocument;
use crate::models::permission::Module;
use crate::services::parent_document_service::{self, CreateParentDocumentInput};

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Creates a parent document. `input.source_path` must be a path the
/// user picked via the native file dialog on the frontend — the
/// frontend never chooses the destination path; that is always derived
/// from `parent_id`/`document_type` inside `parent_document_service`
/// (see Step 9.6.8, resolving Known Issue #6).
#[tauri::command]
pub(crate) fn create_parent_document_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateParentDocumentInput,
) -> Result<ParentDocument, AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Parents)?;
    parent_document_service::create_parent_document(&conn, &documents_root, input)
}

#[tauri::command]
pub(crate) fn get_parent_documents_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    parent_id: i64,
) -> Result<Vec<ParentDocument>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    parent_document_service::get_parent_documents(&conn, parent_id)
}

#[tauri::command]
pub(crate) fn get_parent_document_by_id_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    document_id: i64,
) -> Result<Option<ParentDocument>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Parents)?;
    parent_document_service::get_document_by_id(&conn, document_id)
}

/// Deletes a document record only — never touches the file at
/// `file_path` on disk. `parent_document_service::delete_parent_document`
/// already only removes the database row (see its own doc comment); this
/// command adds nothing beyond the usual `lock_connection` + service call.
#[tauri::command]
pub(crate) fn delete_parent_document_command(state: State<'_, DbState>, auth: State<'_, AuthState>, document_id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Parents)?;
    parent_document_service::delete_parent_document(&conn, document_id)
}

/// Opens `document_id`'s saved file with the operating system's default
/// viewer (PDF, image, or anything else the OS can handle). Deliberately
/// document-scoped: the frontend only ever supplies a `document_id`,
/// never a path — the actual file location is always resolved from
/// SQLite, server-side. This is not a generic "open any file" command.
/// Resolves Known Issue #7 — opening a parent document previously
/// bypassed the command layer entirely.
#[tauri::command]
pub(crate) fn open_parent_document_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    document_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let absolute_path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Parents)?;
        parent_document_service::resolve_parent_document_path(&conn, &documents_root, document_id)?
    };

    app.opener()
        .open_path(absolute_path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| {
            eprintln!("[parent_document] failed to open document {document_id}: {err}");
            AppError::Database("could not open the document".to_string())
        })
}
