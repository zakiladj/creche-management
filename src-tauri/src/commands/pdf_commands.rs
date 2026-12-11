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

/// Characters Windows forbids anywhere in a file name
/// (`< > : " / \ | ? *`), plus control characters. A child or crèche name
/// is free text and could in principle contain one of these (an
/// unescaped `/` in a pasted name, for instance) — this makes the
/// Save-As suggested file name Windows-safe without discarding accented
/// French characters (é, è, ê, à, ç, ô, ù, œ, …), which are all perfectly
/// valid in a Windows file name and must render correctly, unlike the
/// forbidden ASCII punctuation this strips.
const WINDOWS_FORBIDDEN_FILE_NAME_CHARS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Builds a Windows-safe file name component from free-text data (a
/// child's full name, say): forbidden characters and whitespace runs
/// become a single `_`, and any leading/trailing `_` is trimmed. Used by
/// `save_attestation_as` below so a child-specific suggested file name
/// can never collide with another child's or be rejected by the OS's Save
/// dialog.
fn sanitize_file_name_component(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| if WINDOWS_FORBIDDEN_FILE_NAME_CHARS.contains(&c) || c.is_control() { ' ' } else { c })
        .collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join("_")
}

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
    let (path, file_name) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Children)?;
        let path =
            pdf_service::generate_attestation_pdf(&conn, &documents_root, resource_dir.as_deref(), child_id)?;
        let child = child_service::get_child(&conn, child_id)?;
        let child_name = sanitize_file_name_component(&format!("{} {}", child.first_name, child.last_name));
        let registration_number = sanitize_file_name_component(&child.registration_number);
        (path, format!("Attestation_Inscription_{child_name}_{registration_number}.pdf"))
    };
    save_as(&app, &path, &file_name)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_file_name_component_keeps_accented_french_characters() {
        assert_eq!(sanitize_file_name_component("Amel Bénali-Çélik"), "Amel_Bénali-Çélik");
    }

    #[test]
    fn sanitize_file_name_component_replaces_forbidden_windows_characters() {
        assert_eq!(sanitize_file_name_component("A/B\\C:D*E?F\"G<H>I|J"), "A_B_C_D_E_F_G_H_I_J");
    }

    #[test]
    fn sanitize_file_name_component_collapses_whitespace_runs_to_one_underscore() {
        assert_eq!(sanitize_file_name_component("Amel   Haddad"), "Amel_Haddad");
    }

    #[test]
    fn sanitize_file_name_component_produces_different_output_for_different_children() {
        let a = sanitize_file_name_component("Amel Haddad");
        let b = sanitize_file_name_component("Yacine Belkacem");
        assert_ne!(a, b, "two different children must never produce the same suggested file name component");
    }
}
