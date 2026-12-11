use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::employee::Employee;
use crate::models::permission::Module;
use crate::services::employee_document_service;

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

#[tauri::command]
pub(crate) fn import_employee_identity_document_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
    source_path: String,
) -> Result<Employee, AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Employees)?;
    employee_document_service::import_employee_identity_document(&conn, &documents_root, employee_id, &source_path)
}

#[tauri::command]
pub(crate) fn import_employee_diploma_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
    source_path: String,
) -> Result<Employee, AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Employees)?;
    employee_document_service::import_employee_diploma(&conn, &documents_root, employee_id, &source_path)
}

/// Opens `employee_id`'s saved identity document with the operating
/// system's default PDF viewer. Deliberately employee-scoped: the
/// frontend only ever supplies an `employee_id`, never a path — mirrors
/// `open_child_medical_certificate` exactly.
#[tauri::command]
pub(crate) fn open_employee_identity_document_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let absolute_path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Employees)?;
        employee_document_service::resolve_employee_identity_document_path(&conn, &documents_root, employee_id)?
    };

    app.opener()
        .open_path(absolute_path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| {
            eprintln!("[employee_document] failed to open identity document for employee {employee_id}: {err}");
            AppError::Database("could not open the document".to_string())
        })
}

/// Same as `open_employee_identity_document_command`, for the diploma.
#[tauri::command]
pub(crate) fn open_employee_diploma_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    employee_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let absolute_path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Employees)?;
        employee_document_service::resolve_employee_diploma_path(&conn, &documents_root, employee_id)?
    };

    app.opener()
        .open_path(absolute_path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| {
            eprintln!("[employee_document] failed to open diploma for employee {employee_id}: {err}");
            AppError::Database("could not open the document".to_string())
        })
}
