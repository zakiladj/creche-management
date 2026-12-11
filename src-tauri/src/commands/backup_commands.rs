use tauri::{AppHandle, State};

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::backup::{BackupRun, BackupRunKind};
use crate::models::permission::Module;
use crate::services::audit_service;
use crate::services::backup_service::{self, BackupRunningState, BackupStatus, UpdateBackupSettingsInput, VerificationReport};

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

/// Everything the "Sauvegarde et restauration" Settings section needs
/// to render in one call: current configuration, the most recent run,
/// the next scheduled due date, and a bounded recent history.
#[tauri::command]
pub(crate) fn get_backup_status_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<BackupStatus, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Settings)?;
    backup_service::get_backup_status(&conn)
}

/// Raw input for `update_backup_settings_command`, matching
/// `UpdateBackupSettingsInput` exactly. Destination paths are always
/// picked by the user via the native folder dialog on the frontend
/// (the existing `@tauri-apps/plugin-dialog` package, already a
/// dependency) — this command never invents or defaults one.
#[derive(serde::Deserialize)]
pub(crate) struct UpdateBackupSettingsApiInput {
    pub auto_backup_enabled: bool,
    pub local_destination_path: Option<String>,
    pub usb_destination_path: Option<String>,
}

/// Validates and saves the user's own backup configuration (enable/
/// disable weekly auto-backup, local destination, USB destination).
/// Never triggers a backup itself — see `create_backup_command` for
/// that.
#[tauri::command]
pub(crate) fn update_backup_settings_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: UpdateBackupSettingsApiInput,
) -> Result<crate::models::backup::BackupSettings, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Settings)?;
    let settings = backup_service::update_backup_settings(
        &conn,
        UpdateBackupSettingsInput {
            auto_backup_enabled: input.auto_backup_enabled,
            local_destination_path: input.local_destination_path,
            usb_destination_path: input.usb_destination_path,
        },
    )?;
    audit_service::record_event(
        &conn,
        &current,
        AuditAction::SettingsUpdated,
        AuditModule::Settings,
        Some("BACKUP_SETTINGS"),
        None,
        Some("Paramètres de sauvegarde".to_string()),
        None,
    )?;
    Ok(settings)
}

/// "Créer une sauvegarde maintenant" — a manual backup, sharing the
/// exact same engine the weekly scheduler uses
/// (`backup_service::create_backup`), parameterized only by
/// `BackupRunKind::Manual`. Never leaks file contents in the audit
/// entry — only the resulting archive's file *name*.
#[tauri::command]
pub(crate) fn create_backup_command(
    app: AppHandle,
    state: State<'_, DbState>,
    running_state: State<'_, BackupRunningState>,
    auth: State<'_, AuthState>,
) -> Result<BackupRun, AppError> {
    let app_local_data_dir = resolve_app_local_data_dir(&app)?;
    let current = {
        let conn = lock_connection(&state)?;
        auth::require_manage(&auth, &conn, Module::Settings)?
    };

    let run = backup_service::create_backup(&state, &running_state, &app_local_data_dir, BackupRunKind::Manual)?;

    let conn = lock_connection(&state)?;
    let archive_name = run
        .local_archive_path
        .as_deref()
        .and_then(|path| std::path::Path::new(path).file_name())
        .map(|name| name.to_string_lossy().into_owned());
    let label = match (&run.local_status, &run.usb_status) {
        (crate::models::backup::BackupLocalStatus::Success, crate::models::backup::BackupUsbStatus::Success) => {
            "Sauvegarde locale et USB créées avec succès".to_string()
        }
        (crate::models::backup::BackupLocalStatus::Success, _) => "Sauvegarde locale créée avec succès".to_string(),
        _ => "Tentative de sauvegarde échouée".to_string(),
    };
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Settings, Some("BACKUP"), Some(run.id), Some(label), archive_name)?;

    Ok(run)
}

/// Reads and hash-verifies an archive the user picked via the native
/// file picker, without extracting anything — "Vérifier une
/// sauvegarde," and the first of the two explicit steps a restore
/// always goes through. Read-only; gated at `Settings` `VIEW` (not
/// `MANAGE`/admin) since inspecting an archive changes nothing.
///
/// The connection guard is deliberately released (end of this inner
/// block) *before* `verify_backup_archive` runs — that call never
/// touches `conn` at all, it only hashes the archive's own files on
/// disk, which can take a real, non-trivial amount of time for a
/// large backup. Holding the shared connection mutex for that whole
/// duration would block every other command needing it (the hourly
/// backup-scheduler thread, any other open page's data fetch) for no
/// reason — the same "never hold the connection during slow I/O"
/// discipline `build_local_backup` already follows, which this
/// command had not (Restore Intermittent Failure investigation,
/// 2026-10-12).
#[tauri::command]
pub(crate) fn verify_backup_archive_command(state: State<'_, DbState>, auth: State<'_, AuthState>, archive_path: String) -> Result<VerificationReport, AppError> {
    {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Settings)?;
    }
    backup_service::verify_backup_archive(std::path::Path::new(&archive_path))
}

/// Stages an already-verified archive for restoration and writes the
/// marker the application checks for on its *next* startup — the
/// actual data swap never happens while this connection, or any part
/// of the running application, is still using the live database (see
/// `backup_service::recover_or_activate_pending_restore`'s own doc
/// comment). Hard `ADMIN`-only, regardless of whatever the `Settings`
/// permission matrix grants an `ASSISTANT` — the same "ignore the
/// customizable matrix entirely for this one especially sensitive
/// action" treatment the Audit Log and User Management already get.
/// The frontend must show its own explicit "this will replace all
/// current data" warning and obtain confirmation *before* ever
/// calling this command — this command itself performs the
/// (reversible, staging-only) preparation, never a destructive step
/// on its own.
#[tauri::command]
pub(crate) fn stage_restore_command(app: AppHandle, state: State<'_, DbState>, auth: State<'_, AuthState>, archive_path: String) -> Result<(), AppError> {
    let app_local_data_dir = resolve_app_local_data_dir(&app)?;
    let current = {
        let conn = lock_connection(&state)?;
        auth::require_admin(&auth, &conn)?
    };

    backup_service::stage_restore(&app_local_data_dir, std::path::Path::new(&archive_path))?;

    let conn = lock_connection(&state)?;
    let archive_name = std::path::Path::new(&archive_path).file_name().map(|name| name.to_string_lossy().into_owned());
    audit_service::record_event(
        &conn,
        &current,
        AuditAction::Update,
        AuditModule::Settings,
        Some("BACKUP_RESTORE"),
        None,
        Some("Restauration préparée (en attente du redémarrage)".to_string()),
        archive_name,
    )?;

    Ok(())
}

/// Cleanly relaunches the application so a staged restore can be
/// activated at the next startup, before any database connection is
/// open again — the "safe controlled restart" this phase's own spec
/// asks for. Hard `ADMIN`-only, same as `stage_restore_command`: this
/// command only ever makes sense as the final step of that same
/// restore flow. Never returns normally on success (the process
/// restarts); the frontend does not need, and will never receive, a
/// response from a successful call.
#[tauri::command]
pub(crate) fn restart_app_command(app: AppHandle, state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<(), AppError> {
    {
        let conn = lock_connection(&state)?;
        auth::require_admin(&auth, &conn)?;
    }
    app.restart();
}
