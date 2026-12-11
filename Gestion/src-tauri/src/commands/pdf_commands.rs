use std::path::Path;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::permission::Module;
use crate::services::{certificate_service, child_service, pdf_service};

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

fn open_generated_document(app: &AppHandle, path: &Path) -> Result<(), AppError> {
    app.opener()
        .open_path(path.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|err| {
            eprintln!("[pdf] failed to open document at {}: {err}", path.display());
            AppError::Database("could not open the document".to_string())
        })
}

/// Copies `source` to a destination the user picks via a native Save As
/// dialog. The frontend never sees or chooses this destination path — it
/// only triggers the command; Rust resolves the source, shows the dialog,
/// and performs the copy. Returns `Ok(())` whether the user saved a copy
/// or cancelled the dialog (cancelling is not an error).
fn save_as(app: &AppHandle, source: &Path, suggested_file_name: &str) -> Result<(), AppError> {
    let destination = app
        .dialog()
        .file()
        .set_file_name(suggested_file_name)
        .add_filter("PDF", &["pdf"])
        .blocking_save_file();

    let Some(destination) = destination else {
        return Ok(()); // user cancelled — not an error
    };

    let destination_path = destination.into_path().map_err(|err| {
        eprintln!("[pdf] failed to resolve the chosen save destination: {err}");
        AppError::Database("could not save the document".to_string())
    })?;

    std::fs::copy(source, &destination_path).map_err(|err| {
        eprintln!(
            "[pdf] failed to copy document to {}: {err}",
            destination_path.display()
        );
        AppError::Database("could not save the document".to_string())
    })?;

    Ok(())
}

/// Regenerates the attestation PDF from the child's current data and opens
/// it with the OS's default PDF viewer.
#[tauri::command]
pub(crate) fn open_child_attestation(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        pdf_service::generate_attestation_pdf(&conn, &documents_root, resource_dir.as_deref(), child_id)?
    };
    open_generated_document(&app, &path)
}

/// Regenerates the two-page child card PDF and opens it with the OS's
/// default PDF viewer.
#[tauri::command]
pub(crate) fn open_child_card(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        pdf_service::generate_child_card_pdf(&conn, &documents_root, resource_dir.as_deref(), child_id)?
    };
    open_generated_document(&app, &path)
}

/// Regenerates the attestation PDF, then lets the user save a copy of it
/// anywhere via a native Save As dialog.
#[tauri::command]
pub(crate) async fn save_attestation_as(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let (path, registration_number) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        let path =
            pdf_service::generate_attestation_pdf(&conn, &documents_root, resource_dir.as_deref(), child_id)?;
        let child = child_service::get_child(&conn, child_id)?;
        (path, child.registration_number)
    };
    save_as(&app, &path, &format!("attestation-inscription-{registration_number}.pdf"))
}

/// Regenerates the child card PDF, then lets the user save a copy of it
/// anywhere via a native Save As dialog.
#[tauri::command]
pub(crate) async fn save_child_card_as(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let (path, registration_number) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        let path =
            pdf_service::generate_child_card_pdf(&conn, &documents_root, resource_dir.as_deref(), child_id)?;
        let child = child_service::get_child(&conn, child_id)?;
        (path, child.registration_number)
    };
    save_as(&app, &path, &format!("carte-enfant-{registration_number}.pdf"))
}

/// Regenerates the "Reçu de paiement" PDF for one `child_subscriptions`
/// row from its *current* data and opens it with the OS's default PDF
/// viewer — covers both "Open" and "Print" (rule 80: printing happens in
/// that viewer, the same established pattern every other document in
/// this app already uses; no separate print pipeline is introduced).
/// Gated on BOTH `Subscriptions` and `Finance` `VIEW` — a receipt is
/// fundamentally a payment document (it shows a specific amount paid),
/// the same "Reports Security" principle this phase applies to the
/// Payment Report also applies here.
#[tauri::command]
pub(crate) fn open_child_subscription_receipt(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_subscription_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Subscriptions)?;
        auth::require_view(&auth, &conn, Module::Finance)?;
        pdf_service::generate_child_subscription_receipt_pdf(
            &conn,
            &documents_root,
            resource_dir.as_deref(),
            child_subscription_id,
        )?
    };
    open_generated_document(&app, &path)
}

/// Regenerates the receipt PDF, then lets the user save a copy of it
/// anywhere via a native Save As dialog. Same gating as
/// `open_child_subscription_receipt`.
#[tauri::command]
pub(crate) async fn save_child_subscription_receipt_as(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_subscription_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let resource_dir = app.path().resource_dir().ok();
    let path = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Subscriptions)?;
        auth::require_view(&auth, &conn, Module::Finance)?;
        pdf_service::generate_child_subscription_receipt_pdf(
            &conn,
            &documents_root,
            resource_dir.as_deref(),
            child_subscription_id,
        )?
    };
    save_as(&app, &path, &format!("recu-abonnement-{child_subscription_id}.pdf"))
}

/// Lets the user save a copy of the child's *already-uploaded* medical
/// certificate anywhere via a native Save As dialog. Never regenerated —
/// unlike the attestation/card, this file is the parent-supplied original.
#[tauri::command]
pub(crate) async fn save_medical_certificate_as(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<(), AppError> {
    let documents_root = resolve_app_local_data_dir(&app)?;
    let (path, file_name) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        let path = certificate_service::resolve_child_certificate_path(&conn, &documents_root, child_id)?;
        let child = child_service::get_child(&conn, child_id)?;
        let file_name = child
            .medical_certificate_name
            .unwrap_or_else(|| "certificat-medical.pdf".to_string());
        (path, file_name)
    };
    save_as(&app, &path, &file_name)
}
