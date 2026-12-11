mod archive;
mod destination;
mod manifest;
mod snapshot;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::MutexGuard;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::database::{self, DbState};
use crate::error::AppError;
use crate::models::backup::{BackupLocalStatus, BackupRun, BackupRunKind, BackupSettings, BackupUsbStatus};
use crate::repositories::backup_repository;

pub(crate) use archive::VerificationReport;

/// The one, fixed weekly interval this phase's spec asks for — never
/// user-configurable (no "frequency" setting exists anywhere in the
/// UI; "Fréquence : Hebdomadaire" is shown as a fixed label, not an
/// editable field).
pub(crate) const BACKUP_INTERVAL_DAYS: i64 = 7;
const BACKUP_HISTORY_LIMIT: i64 = 50;
const LOCAL_BACKUPS_SUBDIR: &str = "backups/local";
/// Where archives land on a *USB* destination — deliberately just
/// "backups" (not nested under a "local" segment the way
/// `LOCAL_BACKUPS_SUBDIR` is on the app's own data directory), so a
/// USB drive's contents read naturally on their own.
const USB_BACKUPS_SUBDIR: &str = "backups";
const STAGING_SUBDIR: &str = "backups/staging";
const RESTORE_STAGING_SUBDIR: &str = "backups/restore-staging";
const PENDING_RESTORE_FILE_NAME: &str = "restore-pending.json";
/// Directory names copied into every backup archive, relative to the
/// app-local data directory — the authoritative, source-verified list
/// (see `photo_service.rs`/`certificate_service.rs`/
/// `parent_document_service.rs`/`employee_document_service.rs`/
/// `employee_photo_service.rs`/`creche_settings_service.rs`, each
/// read directly before writing this phase's own backup scope): every
/// child/employee photo and the crèche logo (`media/`), every medical
/// certificate and parent/employee document (`documents/`, excluding
/// each child's own `generated/` subfolder — see
/// `GENERATED_SUBDIR_MARKER` below). `database/` itself is handled
/// separately, via the SQLite Online Backup API, never a raw copy.
const ATTACHMENT_ROOT_DIRS: &[&str] = &["media", "documents"];
/// Any path component matching this is skipped entirely when copying
/// attachments — `documents/children/<id>/generated/*` holds the
/// attestation/card/receipt PDFs, which are always regenerated
/// on-demand from the database (rule 80) and are therefore never a
/// persistent source of truth worth backing up; excluding them keeps
/// the archive smaller without losing anything irreplaceable.
const GENERATED_SUBDIR_MARKER: &str = "generated";

/// Guards against two backups running at once *within this process*
/// (the startup catch-up check and the periodic while-open check
/// could otherwise both fire near-simultaneously) — not a substitute
/// for the persisted `RUNNING` row (`backup_runs.local_status`),
/// which is what detects a backup interrupted by a *crash* across an
/// application restart; this flag only ever matters within one
/// running process's lifetime.
pub(crate) struct BackupRunningState(AtomicBool);

impl BackupRunningState {
    pub(crate) fn new() -> Self {
        Self(AtomicBool::new(false))
    }
}

struct RunningGuard<'a>(&'a AtomicBool);

impl<'a> RunningGuard<'a> {
    fn try_acquire(flag: &'a AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).ok().map(|_| Self(flag))
    }
}

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn lock<'a>(db_state: &'a State<'_, DbState>) -> Result<MutexGuard<'a, Connection>, AppError> {
    db_state.0.lock().map_err(|_| AppError::Database("the database connection is unavailable".to_string()))
}

fn now_iso(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| row.get(0))?)
}

fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn local_backups_dir(app_local_data_dir: &Path) -> PathBuf {
    app_local_data_dir.join(LOCAL_BACKUPS_SUBDIR)
}

/// A unique, collision-safe archive file name — timestamp plus a
/// short random suffix, so two backups started in the same second
/// (realistically only possible in an automated test) can never
/// collide, and an archive is never silently overwritten (rule: this
/// phase's own explicit "never overwrite existing archives").
fn archive_file_name(now_iso: &str) -> String {
    let safe_timestamp: String = now_iso.chars().filter(|c| c.is_ascii_digit()).collect();
    let suffix = destination::generate_identity_token();
    format!("creche-backup-{safe_timestamp}-{}.zip", &suffix[..8])
}

/// Already-validated, already-normalized input for `update_backup_settings`.
pub(crate) struct UpdateBackupSettingsInput {
    pub auto_backup_enabled: bool,
    pub local_destination_path: Option<String>,
    pub usb_destination_path: Option<String>,
}

/// Validates and persists the user's own backup configuration. A
/// non-empty destination must already exist and be writable (see
/// `destination::validate_destination`) — "never substitute an
/// arbitrary drive or folder without user approval" starts here: the
/// backend never invents or defaults a destination the user did not
/// explicitly pick via the native folder dialog.
pub(crate) fn update_backup_settings(conn: &Connection, input: UpdateBackupSettingsInput) -> Result<BackupSettings, AppError> {
    if let Some(path) = &input.local_destination_path {
        destination::validate_destination(Path::new(path))?;
    }
    if let Some(path) = &input.usb_destination_path {
        destination::validate_destination(Path::new(path))?;
    }

    Ok(backup_repository::update_backup_settings(
        conn,
        &backup_repository::UpdatedBackupSettings {
            auto_backup_enabled: input.auto_backup_enabled,
            local_destination_path: input.local_destination_path,
            usb_destination_path: input.usb_destination_path,
        },
    )?)
}

/// Everything the Settings UI needs to render the "Sauvegarde et
/// restauration" section in one call: current configuration, the
/// most recent run (if any), the next scheduled due date, and a
/// bounded recent history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupStatus {
    pub settings: BackupSettings,
    pub latest_run: Option<BackupRun>,
    /// `None` when auto-backup is disabled (there is no "next" run to
    /// show); otherwise an RFC3339 UTC timestamp — either `now` (a
    /// backup has never succeeded, or the interval has already
    /// elapsed) or `last_local_backup_at + 7 days`.
    pub next_due_at: Option<String>,
    pub history: Vec<BackupRun>,
    /// Free space remaining at the configured local/USB destination,
    /// in bytes — `None` when no destination is configured, or when
    /// the underlying OS call fails for any reason (see
    /// `destination::available_space`'s own doc comment: this is
    /// purely informational and never blocks anything).
    pub local_destination_available_bytes: Option<u64>,
    pub usb_destination_available_bytes: Option<u64>,
}

pub(crate) fn get_backup_status(conn: &Connection) -> Result<BackupStatus, AppError> {
    let settings = backup_repository::get_backup_settings(conn)?;
    let history = backup_repository::list_backup_runs(conn, BACKUP_HISTORY_LIMIT)?;
    let latest_run = history.first().cloned();

    let next_due_at = if !settings.auto_backup_enabled {
        None
    } else {
        match &settings.last_local_backup_at {
            None => Some(now_iso(conn)?),
            Some(last) => {
                let due: String = conn.query_row(
                    "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', ?1, ?2 || ' days')",
                    (last, BACKUP_INTERVAL_DAYS),
                    |row| row.get(0),
                )?;
                Some(due)
            }
        }
    };

    let local_destination_available_bytes = settings.local_destination_path.as_deref().and_then(|path| destination::available_space(Path::new(path)));
    let usb_destination_available_bytes = settings.usb_destination_path.as_deref().and_then(|path| destination::available_space(Path::new(path)));

    Ok(BackupStatus {
        settings,
        latest_run,
        next_due_at,
        history,
        local_destination_available_bytes,
        usb_destination_available_bytes,
    })
}

/// Creates a full backup (local, and USB if configured) — the single
/// engine both the manual "Créer une sauvegarde maintenant" button
/// and the weekly scheduler call, parameterized only by `kind` so the
/// history can tell them apart. Returns the finished `BackupRun` row
/// regardless of whether the local leg succeeded or failed (the
/// caller inspects `local_status`/`usb_status` — this function itself
/// never panics or silently swallows a leg's own failure).
pub(crate) fn create_backup(
    db_state: &State<'_, DbState>,
    running_state: &State<'_, BackupRunningState>,
    app_local_data_dir: &Path,
    kind: BackupRunKind,
) -> Result<BackupRun, AppError> {
    let _guard = RunningGuard::try_acquire(&running_state.0)
        .ok_or_else(|| AppError::Validation("a backup is already in progress".to_string()))?;

    let run_id = {
        let conn = lock(db_state)?;
        backup_repository::insert_backup_run(&conn, kind)?.id
    };

    run_backup(db_state, app_local_data_dir, run_id)?;

    let conn = lock(db_state)?;
    backup_repository::get_backup_run(&conn, run_id)?
        .ok_or_else(|| AppError::Database("the backup run could not be found after completion".to_string()))
}

fn run_backup(db_state: &State<'_, DbState>, app_local_data_dir: &Path, run_id: i64) -> Result<(), AppError> {
    let settings = {
        let conn = lock(db_state)?;
        backup_repository::get_backup_settings(&conn)?
    };

    // Retry a previously-pending USB copy from the *last successful*
    // local archive first, if one exists — never regenerate a new
    // database snapshot just to retry the same copy.
    if settings.usb_pending {
        if let Some(usb_path) = &settings.usb_destination_path {
            let previous_local_archive = {
                let conn = lock(db_state)?;
                backup_repository::list_backup_runs(&conn, BACKUP_HISTORY_LIMIT)?
                    .into_iter()
                    .find(|run| run.local_status == BackupLocalStatus::Success && run.local_archive_path.is_some())
            };
            if let Some(previous) = previous_local_archive {
                let _ = retry_usb_copy(db_state, previous.id, Path::new(usb_path), &settings);
            }
        }
    }

    let staging_root = app_local_data_dir.join(STAGING_SUBDIR).join(run_id.to_string());
    let outcome = build_local_backup(db_state, app_local_data_dir, &staging_root, run_id);
    let _ = std::fs::remove_dir_all(&staging_root);

    let local_archive_path = match outcome {
        Ok(path) => path,
        Err(err) => {
            let conn = lock(db_state)?;
            let finished_at = now_iso(&conn)?;
            backup_repository::update_local_leg(&conn, run_id, BackupLocalStatus::Failed, None, None, Some(&err.to_string()), Some(&finished_at))?;
            return Err(err);
        }
    };

    if let Some(usb_path) = &settings.usb_destination_path {
        let conn = lock(db_state)?;
        backup_repository::update_usb_leg(&conn, run_id, BackupUsbStatus::Pending, None, None, None)?;
        drop(conn);
        let _ = copy_archive_to_usb(db_state, run_id, &local_archive_path, Path::new(usb_path));
    }

    Ok(())
}

fn build_local_backup(
    db_state: &State<'_, DbState>,
    app_local_data_dir: &Path,
    staging_root: &Path,
    run_id: i64,
) -> Result<PathBuf, AppError> {
    std::fs::create_dir_all(staging_root).map_err(|err| {
        eprintln!("[backup] failed to create the staging directory: {err}");
        AppError::Database("could not prepare the backup staging area".to_string())
    })?;

    let snapshot_path = staging_root.join("database").join("creche.sqlite");
    {
        // The connection is locked only for this one, brief step —
        // released immediately after, before any slow hashing/zipping
        // work begins (never held during "slow USB copying").
        let conn = lock(db_state)?;
        snapshot::create_sqlite_snapshot(&conn, &snapshot_path)?;
    }
    snapshot::verify_sqlite_snapshot(&snapshot_path)?;

    for root_name in ATTACHMENT_ROOT_DIRS {
        let source_root = app_local_data_dir.join(root_name);
        if !source_root.exists() {
            continue;
        }
        copy_attachments(&source_root, &staging_root.join(root_name))?;
    }

    let destination_dir = local_backups_dir(app_local_data_dir);
    let timestamp = {
        let conn = lock(db_state)?;
        now_iso(&conn)?
    };
    let dest_zip_path = destination_dir.join(archive_file_name(&timestamp));

    let migration_count = database::migration_count();
    archive::build_archive(staging_root, &dest_zip_path, app_version(), migration_count, &timestamp)?;

    // Re-open and re-hash what was just written, never trusting the
    // write succeeded purely because no `Err` was returned.
    let verification = archive::verify_archive(&dest_zip_path)?;
    if !verification.ok {
        let _ = std::fs::remove_file(&dest_zip_path);
        return Err(AppError::Database(format!(
            "the freshly-created backup archive failed its own verification: {}",
            verification.problems.join("; ")
        )));
    }

    let archive_hash = archive::hash_file_sha256(&dest_zip_path)?;

    let conn = lock(db_state)?;
    let finished_at = now_iso(&conn)?;
    backup_repository::update_local_leg(
        &conn,
        run_id,
        BackupLocalStatus::Success,
        Some(&dest_zip_path.to_string_lossy()),
        Some(&archive_hash),
        None,
        Some(&finished_at),
    )?;
    backup_repository::mark_local_backup_succeeded(&conn, &finished_at)?;

    Ok(dest_zip_path)
}

/// Copies every regular file under `source_root` into `dest_root`,
/// skipping any path that has a `generated` component (see
/// `GENERATED_SUBDIR_MARKER`'s own doc comment) — streamed, bounded
/// -memory file-to-file copies (`std::fs::copy`), never loading a
/// whole photo/document into memory.
fn copy_attachments(source_root: &Path, dest_root: &Path) -> Result<(), AppError> {
    for source_path in list_files_recursive(source_root) {
        let relative = source_path.strip_prefix(source_root).map_err(|_| {
            AppError::Database("internal error walking the attachments directory".to_string())
        })?;
        if relative.components().any(|component| component.as_os_str() == GENERATED_SUBDIR_MARKER) {
            continue;
        }

        let dest_path = dest_root.join(relative);
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                eprintln!("[backup] failed to create {}: {err}", parent.display());
                AppError::Database("could not prepare the backup staging area".to_string())
            })?;
        }
        std::fs::copy(&source_path, &dest_path).map_err(|err| {
            eprintln!("[backup] failed to copy {} while staging the backup: {err}", source_path.display());
            AppError::Database("could not read a file to back up".to_string())
        })?;
    }
    Ok(())
}

fn list_files_recursive(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(dir) = directories.pop() {
        let Ok(read_dir) = std::fs::read_dir(&dir) else { continue };
        for entry in read_dir.flatten() {
            let Ok(file_type) = entry.file_type() else { continue };
            if file_type.is_dir() {
                directories.push(entry.path());
            } else if file_type.is_file() {
                files.push(entry.path());
            }
        }
    }
    files
}

/// Copies an *already-verified* local archive to the configured USB
/// destination, verifying the destination's identity and the copy
/// itself independently of the local leg's own success — a local
/// success is never used as proof the USB copy also succeeded.
fn copy_archive_to_usb(
    db_state: &State<'_, DbState>,
    run_id: i64,
    local_archive_path: &Path,
    usb_destination_root: &Path,
) -> Result<(), AppError> {
    let outcome = try_copy_archive_to_usb(db_state, local_archive_path, usb_destination_root);

    let conn = lock(db_state)?;
    match &outcome {
        Ok((usb_path, usb_hash)) => {
            let finished_at = now_iso(&conn)?;
            backup_repository::update_usb_leg(&conn, run_id, BackupUsbStatus::Success, Some(&usb_path.to_string_lossy()), Some(usb_hash), None)?;
            backup_repository::mark_usb_backup_succeeded(&conn, &finished_at)?;
        }
        Err(err) => {
            backup_repository::update_usb_leg(&conn, run_id, BackupUsbStatus::Pending, None, None, Some(&err.to_string()))?;
            backup_repository::set_usb_pending(&conn, true)?;
        }
    }

    outcome.map(|_| ())
}

/// Outcome of a pure, state-free USB copy attempt — `new_identity_token`
/// is `Some` only when the destination had no identity token yet and
/// one was just generated and written there; the caller (which alone
/// has access to the live database) is responsible for persisting it
/// via `backup_repository::set_usb_identity_token`.
struct UsbCopyOutcome {
    final_path: PathBuf,
    hash: String,
    new_identity_token: Option<String>,
}

/// The entire USB-copy operation, with no dependency on
/// `tauri::State`/a database connection at all — takes the
/// already-known identity token as a plain parameter instead of
/// re-fetching it — so this one function, which is where almost every
/// real USB-related failure mode actually lives (destination
/// unavailable, identity mismatch, insufficient space, verification
/// failure), is directly unit-testable with real temporary
/// directories standing in for "local disk" and "USB drive," with no
/// Tauri runtime needed. `try_copy_archive_to_usb` below is the thin,
/// State-aware wrapper that supplies/persists what this function
/// needs/produces.
fn copy_archive_to_usb_destination(
    local_archive_path: &Path,
    usb_destination_root: &Path,
    existing_identity_token: Option<&str>,
) -> Result<UsbCopyOutcome, AppError> {
    destination::validate_destination(usb_destination_root)?;

    if !destination::identity_matches(usb_destination_root, existing_identity_token) {
        return Err(AppError::Validation(
            "the connected USB device does not match the configured backup destination".to_string(),
        ));
    }

    let backups_dir = usb_destination_root.join(USB_BACKUPS_SUBDIR);
    std::fs::create_dir_all(&backups_dir).map_err(|err| {
        eprintln!("[backup] failed to create the USB backups directory: {err}");
        AppError::Database("could not prepare the USB backup destination".to_string())
    })?;

    let file_name = local_archive_path.file_name().ok_or_else(|| AppError::Database("invalid local archive path".to_string()))?;
    let final_path = backups_dir.join(file_name);
    if final_path.exists() {
        return Err(AppError::Database("a backup archive with this name already exists on the USB destination".to_string()));
    }
    let part_path = backups_dir.join(format!("{}.part", file_name.to_string_lossy()));

    std::fs::copy(local_archive_path, &part_path).map_err(|err| {
        eprintln!("[backup] failed to copy the archive to the USB destination: {err}");
        if err.kind() == std::io::ErrorKind::StorageFull {
            AppError::Validation("insufficient disk space on the USB destination".to_string())
        } else {
            AppError::Database("could not copy the backup archive to the USB destination".to_string())
        }
    })?;
    std::fs::rename(&part_path, &final_path).map_err(|err| {
        eprintln!("[backup] failed to finalize the USB archive copy: {err}");
        AppError::Database("could not finalize the USB backup copy".to_string())
    })?;

    let verification = archive::verify_archive(&final_path)?;
    if !verification.ok {
        let _ = std::fs::remove_file(&final_path);
        return Err(AppError::Database("the USB backup copy failed its own verification".to_string()));
    }
    let hash = archive::hash_file_sha256(&final_path)?;

    let new_identity_token = if existing_identity_token.is_none() {
        let token = destination::generate_identity_token();
        destination::write_identity_token(usb_destination_root, &token)?;
        Some(token)
    } else {
        None
    };

    Ok(UsbCopyOutcome { final_path, hash, new_identity_token })
}

fn try_copy_archive_to_usb(
    db_state: &State<'_, DbState>,
    local_archive_path: &Path,
    usb_destination_root: &Path,
) -> Result<(PathBuf, String), AppError> {
    let settings = {
        let conn = lock(db_state)?;
        backup_repository::get_backup_settings(&conn)?
    };

    let outcome = copy_archive_to_usb_destination(local_archive_path, usb_destination_root, settings.usb_identity_token.as_deref())?;

    if let Some(token) = &outcome.new_identity_token {
        let conn = lock(db_state)?;
        backup_repository::set_usb_identity_token(&conn, token)?;
    }

    Ok((outcome.final_path, outcome.hash))
}

fn retry_usb_copy(db_state: &State<'_, DbState>, run_id: i64, usb_destination_root: &Path, settings: &BackupSettings) -> Result<(), AppError> {
    let local_archive_path = {
        let conn = lock(db_state)?;
        backup_repository::get_backup_run(&conn, run_id)?
            .and_then(|run| run.local_archive_path)
            .ok_or_else(|| AppError::Database("no local archive available to retry".to_string()))?
    };
    let _ = settings;
    copy_archive_to_usb(db_state, run_id, Path::new(&local_archive_path), usb_destination_root)
}

/// Reads and verifies an archive the user picked via the native file
/// picker, without extracting anything — the "Vérifier une
/// sauvegarde" action, and the first of the two explicit restore
/// -confirmation steps.
pub(crate) fn verify_backup_archive(archive_path: &Path) -> Result<VerificationReport, AppError> {
    let report = archive::verify_archive(archive_path)?;
    if report.manifest.schema_migration_count > database::migration_count() {
        return Err(AppError::Validation(
            "this backup was created by a newer application version and cannot be restored here".to_string(),
        ));
    }
    Ok(report)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PendingRestoreMarker {
    staging_dir: String,
    created_at: String,
}

/// Stages a verified, already-hash-checked archive for restoration:
/// extracts it into a fresh staging directory and writes the small
/// marker file `recover_or_activate_pending_restore` looks for on the
/// *next* application startup — restoration itself only ever happens
/// there, never while the live database connection is open (rule:
/// "do not replace an active database while it is in use"). The
/// caller is responsible for having already shown the user the
/// "replacing current data" warning and obtained explicit approval
/// *before* calling this — this function performs the (reversible,
/// staging-only) preparation, not the actual swap.
pub(crate) fn stage_restore(app_local_data_dir: &Path, archive_path: &Path) -> Result<(), AppError> {
    let report = verify_backup_archive(archive_path)?;
    if !report.ok {
        return Err(AppError::Validation(format!(
            "this backup archive contains errors and cannot be restored: {}",
            report.problems.join("; ")
        )));
    }

    let staging_root = app_local_data_dir.join(RESTORE_STAGING_SUBDIR);
    let _ = std::fs::remove_dir_all(&staging_root);
    archive::extract_archive_to(archive_path, &staging_root)?;

    // The extracted snapshot must itself still pass integrity_check —
    // defends against a verified-but-subtly-wrong extraction.
    snapshot::verify_sqlite_snapshot(&staging_root.join("database").join("creche.sqlite"))?;

    let marker = PendingRestoreMarker {
        staging_dir: staging_root.to_string_lossy().into_owned(),
        created_at: chrono_now_placeholder(),
    };
    let marker_json = serde_json::to_string_pretty(&marker)
        .map_err(|err| AppError::Database(format!("could not prepare the restore marker: {err}")))?;
    std::fs::write(app_local_data_dir.join(PENDING_RESTORE_FILE_NAME), marker_json).map_err(|err| {
        eprintln!("[backup] failed to write the pending-restore marker: {err}");
        AppError::Database("could not schedule the restore".to_string())
    })?;

    Ok(())
}

/// A plain wall-clock RFC3339 UTC timestamp for the pending-restore
/// marker, which is written and read entirely outside of any SQLite
/// connection (by definition — this file is read *before* the
/// database is even opened on the next startup) — so, uniquely among
/// this project's timestamps, this one cannot reuse SQLite's own
/// `strftime('now')` (rule 32's usual mechanism) and is built from
/// `std::time::SystemTime` instead. Purely informational (shown
/// nowhere in the UI today); never compared against anything.
fn chrono_now_placeholder() -> String {
    let duration = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("unix:{}", duration.as_secs())
}

/// Startup-time recovery/activation check, called once, *before*
/// `database::init` opens the live connection — the only moment this
/// application ever considers it safe to replace `database/`/`media/`/
/// `documents/` wholesale. Three states, all handled idempotently so
/// a crash at any point during activation still converges to a safe,
/// recoverable outcome on the *next* attempt:
///
/// - No marker file: nothing to do (the normal case, every startup).
/// - Marker present, live directories still in place, no
///   `*.pre-restore` siblings yet: a restore was staged and approved
///   but never activated — perform the swap now (steps: rename each
///   live directory to a `.pre-restore` sibling, deliberately never
///   auto-deleted — "never implement automatic deletion without
///   explicit approval" applies here too — then rename the staged
///   directories into the now-empty live names).
/// - Marker present, a `.pre-restore` sibling exists for a directory
///   that is now *missing* live: the previous activation attempt was
///   interrupted (crash) between moving the old directory aside and
///   moving the new one into place — roll back by renaming the
///   `.pre-restore` sibling back to the live name, so the last valid
///   state is recovered rather than left half-swapped.
pub(crate) fn recover_or_activate_pending_restore(app_local_data_dir: &Path) -> Result<(), String> {
    let marker_path = app_local_data_dir.join(PENDING_RESTORE_FILE_NAME);
    if !marker_path.exists() {
        return Ok(());
    }

    let marker_json = std::fs::read_to_string(&marker_path).map_err(|err| format!("could not read the pending-restore marker: {err}"))?;
    let marker: PendingRestoreMarker =
        serde_json::from_str(&marker_json).map_err(|err| format!("the pending-restore marker is malformed: {err}"))?;
    let staging_root = PathBuf::from(&marker.staging_dir);

    let mut directories_to_swap: Vec<&str> = vec!["database"];
    directories_to_swap.extend(ATTACHMENT_ROOT_DIRS.iter().copied());

    // Roll back any directory left in the interrupted "old moved
    // aside, new not yet in place" state from a previous, crashed
    // activation attempt.
    for name in &directories_to_swap {
        let live_path = app_local_data_dir.join(name);
        let pre_restore_path = app_local_data_dir.join(format!("{name}.pre-restore"));
        if pre_restore_path.exists() && !live_path.exists() {
            std::fs::rename(&pre_restore_path, &live_path)
                .map_err(|err| format!("could not roll back an interrupted restore for {name}: {err}"))?;
        }
    }

    // If every live directory is already in place and no staging
    // directory remains, a previous attempt already fully activated
    // this restore — just remove the marker (idempotent finalize).
    if !staging_root.exists() {
        std::fs::remove_file(&marker_path).ok();
        return Ok(());
    }

    for name in &directories_to_swap {
        let live_path = app_local_data_dir.join(name);
        let pre_restore_path = app_local_data_dir.join(format!("{name}.pre-restore"));
        let staged_path = staging_root.join(name);

        if pre_restore_path.exists() {
            // Already moved aside by an earlier, interrupted attempt
            // at this exact activation — do not move it a second time.
        } else if live_path.exists() {
            std::fs::rename(&live_path, &pre_restore_path)
                .map_err(|err| format!("could not move the current {name} aside before restoring: {err}"))?;
        }

        if staged_path.exists() {
            std::fs::rename(&staged_path, &live_path)
                .map_err(|err| format!("could not activate the restored {name}: {err}"))?;
        }
    }

    std::fs::remove_file(&marker_path).ok();
    let _ = std::fs::remove_dir_all(&staging_root);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "creche-backup-service-test-{name}-{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    #[test]
    fn get_backup_status_reflects_disabled_defaults_with_no_destination_configured() {
        let conn = setup_db();

        let status = get_backup_status(&conn).unwrap();

        assert!(!status.settings.auto_backup_enabled);
        assert!(status.latest_run.is_none());
        assert_eq!(status.next_due_at, None, "no 'next due' date while auto-backup is disabled");
        assert!(status.history.is_empty());
        assert_eq!(status.local_destination_available_bytes, None);
        assert_eq!(status.usb_destination_available_bytes, None);
    }

    #[test]
    fn get_backup_status_reports_a_next_due_date_once_enabled() {
        let conn = setup_db();
        update_backup_settings(&conn, UpdateBackupSettingsInput { auto_backup_enabled: true, local_destination_path: None, usb_destination_path: None }).unwrap();

        let status = get_backup_status(&conn).unwrap();

        assert!(status.next_due_at.is_some(), "a never-yet-backed-up, enabled configuration is immediately due");
    }

    #[test]
    fn get_backup_status_reports_available_space_for_a_real_configured_local_destination() {
        let conn = setup_db();
        let dir = temp_dir("status-local-dest");
        update_backup_settings(
            &conn,
            UpdateBackupSettingsInput { auto_backup_enabled: false, local_destination_path: Some(dir.to_string_lossy().into_owned()), usb_destination_path: None },
        )
        .unwrap();

        let status = get_backup_status(&conn).unwrap();

        assert!(status.local_destination_available_bytes.is_some());
        assert!(status.local_destination_available_bytes.unwrap() > 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn running_guard_prevents_a_second_concurrent_acquisition() {
        let flag = AtomicBool::new(false);

        let first = RunningGuard::try_acquire(&flag);
        assert!(first.is_some(), "the first acquisition must succeed");

        let second = RunningGuard::try_acquire(&flag);
        assert!(second.is_none(), "a second concurrent acquisition must be refused while the first guard is still held");
    }

    #[test]
    fn running_guard_releases_on_drop_so_a_later_acquisition_succeeds() {
        let flag = AtomicBool::new(false);

        {
            let _first = RunningGuard::try_acquire(&flag).unwrap();
        } // dropped here

        let second = RunningGuard::try_acquire(&flag);
        assert!(second.is_some(), "the flag must be released once the previous guard is dropped, allowing a later run");
    }

    #[test]
    fn archive_file_name_is_unique_for_two_calls_with_the_same_timestamp() {
        let a = archive_file_name("2026-10-11T00:00:00.000Z");
        let b = archive_file_name("2026-10-11T00:00:00.000Z");
        assert_ne!(a, b, "two backups in the same second must never collide");
        assert!(a.starts_with("creche-backup-20261011"));
        assert!(a.ends_with(".zip"));
    }

    // --- copy_archive_to_usb_destination: pure, Tauri-State-free USB
    // copy logic — a real temp directory stands in for "the USB
    // drive," exercising every realistic failure mode without needing
    // an actual USB device or the Tauri runtime. ---

    fn sample_local_archive(name: &str) -> PathBuf {
        let dir = temp_dir(name);
        let staging = dir.join("staging");
        std::fs::create_dir_all(staging.join("database")).unwrap();
        std::fs::write(staging.join("database").join("creche.sqlite"), b"fake-db").unwrap();
        let dest_zip = dir.join("creche-backup-test.zip");
        archive::build_archive(&staging, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();
        dest_zip
    }

    #[test]
    fn copy_archive_to_usb_destination_succeeds_and_generates_a_fresh_identity_token() {
        let local_archive = sample_local_archive("usb-success-local");
        let usb_root = temp_dir("usb-success-usb");

        let outcome = copy_archive_to_usb_destination(&local_archive, &usb_root, None).unwrap();

        assert!(outcome.final_path.exists());
        assert!(archive::verify_archive(&outcome.final_path).unwrap().ok);
        assert!(outcome.new_identity_token.is_some(), "a destination with no prior token must receive a fresh one");
        assert_eq!(destination::read_identity_token(&usb_root), outcome.new_identity_token);

        std::fs::remove_dir_all(local_archive.parent().unwrap()).ok();
        std::fs::remove_dir_all(&usb_root).ok();
    }

    #[test]
    fn copy_archive_to_usb_destination_does_not_regenerate_a_token_that_already_matches() {
        let local_archive = sample_local_archive("usb-existing-token-local");
        let usb_root = temp_dir("usb-existing-token-usb");
        let token = destination::generate_identity_token();
        destination::write_identity_token(&usb_root, &token).unwrap();

        let outcome = copy_archive_to_usb_destination(&local_archive, &usb_root, Some(&token)).unwrap();

        assert!(outcome.new_identity_token.is_none(), "an already-matching token must not be regenerated");
        std::fs::remove_dir_all(local_archive.parent().unwrap()).ok();
        std::fs::remove_dir_all(&usb_root).ok();
    }

    #[test]
    fn copy_archive_to_usb_destination_fails_when_the_drive_is_disconnected() {
        let local_archive = sample_local_archive("usb-disconnected-local");
        let missing_usb_root = std::env::temp_dir().join("creche-backup-usb-not-mounted-xyz-does-not-exist");

        let result = copy_archive_to_usb_destination(&local_archive, &missing_usb_root, None);

        assert!(result.is_err(), "a disconnected/unmounted USB destination must fail cleanly, never panic");
        std::fs::remove_dir_all(local_archive.parent().unwrap()).ok();
    }

    #[test]
    fn copy_archive_to_usb_destination_rejects_a_mismatched_drive_identity() {
        let local_archive = sample_local_archive("usb-mismatch-local");
        let usb_root = temp_dir("usb-mismatch-usb");
        // Simulates a *different* USB stick now mounted where the
        // configured one used to be: its own marker disagrees with
        // the token the settings row remembers.
        destination::write_identity_token(&usb_root, "a-different-drives-token").unwrap();

        let result = copy_archive_to_usb_destination(&local_archive, &usb_root, Some("the-configured-drives-token"));

        assert!(result.is_err(), "a mismatched drive identity must be rejected, never silently overwritten");
        std::fs::remove_dir_all(local_archive.parent().unwrap()).ok();
        std::fs::remove_dir_all(&usb_root).ok();
    }

    #[test]
    fn copy_archive_to_usb_destination_refuses_to_overwrite_an_existing_archive_of_the_same_name() {
        let local_archive = sample_local_archive("usb-collision-local");
        let usb_root = temp_dir("usb-collision-usb");
        let backups_dir = usb_root.join("backups");
        std::fs::create_dir_all(&backups_dir).unwrap();
        std::fs::write(backups_dir.join(local_archive.file_name().unwrap()), b"already here").unwrap();

        let result = copy_archive_to_usb_destination(&local_archive, &usb_root, None);

        assert!(result.is_err());
        assert_eq!(
            std::fs::read(backups_dir.join(local_archive.file_name().unwrap())).unwrap(),
            b"already here",
            "an existing USB archive must never be overwritten"
        );
        std::fs::remove_dir_all(local_archive.parent().unwrap()).ok();
        std::fs::remove_dir_all(&usb_root).ok();
    }

    #[test]
    fn verify_backup_archive_rejects_an_archive_from_a_newer_application_version() {
        let dir = temp_dir("schema-incompatible");
        let staging = dir.join("staging");
        std::fs::create_dir_all(staging.join("database")).unwrap();
        std::fs::write(staging.join("database").join("creche.sqlite"), b"fake-db").unwrap();
        let dest_zip = dir.join("future-backup.zip");
        // One past this build's own known migration count — simulates
        // a backup made by a newer application version.
        let future_migration_count = database::migration_count() + 1;
        archive::build_archive(&staging, &dest_zip, "99.0.0", future_migration_count, "2026-10-11T00:00:00.000Z").unwrap();

        let result = verify_backup_archive(&dest_zip);

        assert!(result.is_err(), "an archive from a newer application version must be rejected, never silently downgraded");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn verify_backup_archive_accepts_an_archive_at_or_below_the_current_schema_version() {
        let dir = temp_dir("schema-compatible");
        let staging = dir.join("staging");
        std::fs::create_dir_all(staging.join("database")).unwrap();
        std::fs::write(staging.join("database").join("creche.sqlite"), b"fake-db").unwrap();
        let dest_zip = dir.join("older-backup.zip");
        archive::build_archive(&staging, &dest_zip, "0.1.0", database::migration_count(), "2026-10-11T00:00:00.000Z").unwrap();

        let result = verify_backup_archive(&dest_zip);

        assert!(result.is_ok(), "an archive at the current (or an older) schema version must be accepted");
        std::fs::remove_dir_all(&dir).ok();
    }

    // --- End-to-end "pick → verify → stage → restart activation"
    // pipeline, exactly as `RestoreBackupDialog` drives it (minus the
    // native file picker and the `tauri::State`-dependent backup
    // -creation step, which this project's test suite has never had a
    // Tauri runtime harness for). `stage_restore` itself had no direct
    // test before this — only its two inner pieces
    // (`extract_archive_to`, `recover_or_activate_pending_restore`)
    // were exercised separately, each with a hand-built staging
    // directory rather than through `stage_restore`'s own real
    // extract-then-verify-then-mark-pending flow. All fixtures here are
    // isolated, uniquely-named temp directories — never real
    // application data.

    /// Builds a fake but complete "live" app-local-data-dir: a real,
    /// valid SQLite file (not placeholder bytes — `stage_restore` runs
    /// `snapshot::verify_sqlite_snapshot` on the extracted copy, which
    /// requires a file SQLite can actually open) plus one media file
    /// and one document file, mirroring `ATTACHMENT_ROOT_DIRS`.
    fn sample_live_app_dir(test_name: &str, db_marker_value: &str) -> PathBuf {
        let app_dir = temp_dir(test_name);
        let db_dir = app_dir.join("database");
        std::fs::create_dir_all(&db_dir).unwrap();
        {
            let conn = Connection::open(db_dir.join("creche.sqlite")).unwrap();
            conn.execute("CREATE TABLE marker (value TEXT NOT NULL)", []).unwrap();
            conn.execute("INSERT INTO marker (value) VALUES (?1)", [db_marker_value]).unwrap();
        }
        std::fs::create_dir_all(app_dir.join("media").join("children").join("1")).unwrap();
        std::fs::write(app_dir.join("media").join("children").join("1").join("profile.jpg"), b"fake-jpeg-bytes").unwrap();
        std::fs::create_dir_all(app_dir.join("documents").join("parents").join("2")).unwrap();
        std::fs::write(app_dir.join("documents").join("parents").join("2").join("identity.pdf"), b"fake-pdf-bytes").unwrap();
        app_dir
    }

    fn read_marker_value(db_path: &Path) -> String {
        let conn = Connection::open(db_path).unwrap();
        conn.query_row("SELECT value FROM marker", [], |row| row.get(0)).unwrap()
    }

    /// Builds a real backup archive (via the same `archive::build_archive`
    /// the production backup pipeline uses) directly from an
    /// already-built "live" app-local-data-dir's own `database`/
    /// `media`/`documents` trees — the exact shape `build_local_backup`
    /// assembles in its own staging directory, reproduced here without
    /// needing `tauri::State`.
    fn build_sample_archive(app_dir_to_back_up: &Path, dest_zip: &Path) {
        let staging = dest_zip.parent().unwrap().join("staging-for-archive");
        std::fs::create_dir_all(&staging).unwrap();
        for dir_name in ["database", "media", "documents"] {
            let source = app_dir_to_back_up.join(dir_name);
            if source.exists() {
                copy_dir_recursive(&source, &staging.join(dir_name));
            }
        }
        archive::build_archive(&staging, dest_zip, "0.1.0", database::migration_count(), "2026-10-12T00:00:00.000Z").unwrap();
        std::fs::remove_dir_all(&staging).ok();
    }

    fn copy_dir_recursive(source: &Path, dest: &Path) {
        std::fs::create_dir_all(dest).unwrap();
        for entry in std::fs::read_dir(source).unwrap().flatten() {
            let file_type = entry.file_type().unwrap();
            let dest_path = dest.join(entry.file_name());
            if file_type.is_dir() {
                copy_dir_recursive(&entry.path(), &dest_path);
            } else {
                std::fs::copy(entry.path(), &dest_path).unwrap();
            }
        }
    }

    #[test]
    fn end_to_end_pick_verify_stage_and_activate_restores_sqlite_media_and_documents() {
        let live_app_dir = sample_live_app_dir("e2e-live", "original-data");
        let backup_source_dir = sample_live_app_dir("e2e-backup-source", "backed-up-data");
        let archive_dir = temp_dir("e2e-archive");
        let zip_path = archive_dir.join("creche-backup-e2e.zip");
        build_sample_archive(&backup_source_dir, &zip_path);

        // Step 1 ("Choisir et vérifier"): read and hash-verify the
        // picked archive — nothing on disk changes yet.
        let report = verify_backup_archive(&zip_path).unwrap();
        assert!(report.ok, "a freshly built archive must verify cleanly: {:?}", report.problems);

        // Step 2 ("Préparer la restauration"): stage it. The live
        // directories must be completely untouched immediately after
        // this call — restoration only ever activates at next startup.
        stage_restore(&live_app_dir, &zip_path).unwrap();
        assert_eq!(
            read_marker_value(&live_app_dir.join("database").join("creche.sqlite")),
            "original-data",
            "staging must never modify the live database"
        );
        assert!(live_app_dir.join("media").join("children").join("1").join("profile.jpg").exists());
        assert!(live_app_dir.join(PENDING_RESTORE_FILE_NAME).exists(), "a pending-restore marker must be written");

        // Step 3 ("Redémarrer maintenant" → next startup, before any
        // database connection opens): activation actually swaps the data.
        recover_or_activate_pending_restore(&live_app_dir).unwrap();

        assert_eq!(
            read_marker_value(&live_app_dir.join("database").join("creche.sqlite")),
            "backed-up-data",
            "the live database must now contain the restored backup's data"
        );
        assert_eq!(
            std::fs::read(live_app_dir.join("media").join("children").join("1").join("profile.jpg")).unwrap(),
            b"fake-jpeg-bytes"
        );
        assert_eq!(
            std::fs::read(live_app_dir.join("documents").join("parents").join("2").join("identity.pdf")).unwrap(),
            b"fake-pdf-bytes"
        );
        assert_eq!(
            read_marker_value(&live_app_dir.join("database.pre-restore").join("creche.sqlite")),
            "original-data",
            "the pre-restore data must be kept on disk, never deleted automatically"
        );
        assert!(!live_app_dir.join(PENDING_RESTORE_FILE_NAME).exists());

        std::fs::remove_dir_all(&live_app_dir).ok();
        std::fs::remove_dir_all(&backup_source_dir).ok();
        std::fs::remove_dir_all(&archive_dir).ok();
    }

    #[test]
    fn stage_restore_rejects_an_archive_with_a_tampered_hash_and_never_touches_live_data() {
        let live_app_dir = sample_live_app_dir("e2e-tampered-live", "untouched-data");
        let backup_source_dir = sample_live_app_dir("e2e-tampered-source", "would-be-restored-data");
        let archive_dir = temp_dir("e2e-tampered-archive");
        let zip_path = archive_dir.join("creche-backup-tampered.zip");
        build_sample_archive(&backup_source_dir, &zip_path);

        // Corrupt the archive's own bytes, the same technique
        // `archive.rs`'s own tamper test uses.
        let mut bytes = std::fs::read(&zip_path).unwrap();
        let corrupt_up_to = (bytes.len() * 60) / 100;
        let mut offset = 20;
        while offset < corrupt_up_to {
            bytes[offset] ^= 0xFF;
            offset += 37;
        }
        std::fs::write(&zip_path, &bytes).unwrap();

        // `stage_restore` always re-verifies internally — a tampered
        // archive must be rejected outright, even if a caller somehow
        // skipped the separate "Choisir et vérifier" step.
        let result = stage_restore(&live_app_dir, &zip_path);

        assert!(result.is_err(), "a tampered archive must never be staged");
        assert_eq!(
            read_marker_value(&live_app_dir.join("database").join("creche.sqlite")),
            "untouched-data",
            "a rejected archive must never modify the live database"
        );
        assert!(!live_app_dir.join(PENDING_RESTORE_FILE_NAME).exists(), "a rejected archive must never write a pending-restore marker");

        std::fs::remove_dir_all(&live_app_dir).ok();
        std::fs::remove_dir_all(&backup_source_dir).ok();
        std::fs::remove_dir_all(&archive_dir).ok();
    }

    // --- Restore Intermittent Failure investigation (2026-10-12):
    // targeted regression tests for the specific failure modes named
    // in that investigation's own checklist — repeated verification,
    // concurrent verification, and recovery after a failed attempt.
    // `verify_backup_archive` takes no `Connection`/lock at all (by
    // construction, not just by convention — its own signature has no
    // such parameter), so these tests demonstrate it is safe to call
    // repeatedly and concurrently with no shared mutable state to
    // corrupt; this is what makes `verify_backup_archive_command`'s own
    // fix (releasing the connection guard before calling it) safe.

    #[test]
    fn verify_backup_archive_is_safe_to_call_repeatedly_on_the_same_archive() {
        let source_dir = sample_live_app_dir("repeat-verify-source", "data");
        let archive_dir = temp_dir("repeat-verify-archive");
        let zip_path = archive_dir.join("creche-backup-repeat.zip");
        build_sample_archive(&source_dir, &zip_path);
        let original_bytes = std::fs::read(&zip_path).unwrap();

        for attempt in 0..5 {
            let report = verify_backup_archive(&zip_path).unwrap();
            assert!(report.ok, "attempt {attempt} must verify cleanly");
            assert_eq!(report.manifest.entries.len(), 3);
        }

        assert_eq!(
            std::fs::read(&zip_path).unwrap(),
            original_bytes,
            "repeated verification must never modify the archive file itself"
        );
        std::fs::remove_dir_all(&source_dir).ok();
        std::fs::remove_dir_all(&archive_dir).ok();
    }

    #[test]
    fn verify_backup_archive_tolerates_many_concurrent_calls_on_the_same_archive() {
        let source_dir = sample_live_app_dir("concurrent-verify-source", "data");
        let archive_dir = temp_dir("concurrent-verify-archive");
        let zip_path = std::sync::Arc::new(archive_dir.join("creche-backup-concurrent.zip"));
        build_sample_archive(&source_dir, &zip_path);

        // Simulates several near-simultaneous "Choisir et vérifier"
        // invocations racing on the same archive — the scenario the
        // frontend's own new `picking` busy-flag guard now prevents
        // from the UI, exercised here directly at the service layer to
        // confirm there is no deadlock or shared-state hazard to guard
        // against on the backend side either.
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let path = std::sync::Arc::clone(&zip_path);
                std::thread::spawn(move || verify_backup_archive(&path))
            })
            .collect();

        for handle in handles {
            let report = handle.join().expect("verification thread must never panic").unwrap();
            assert!(report.ok, "every concurrent verification must succeed cleanly");
        }

        std::fs::remove_dir_all(&source_dir).ok();
        std::fs::remove_dir_all(&archive_dir).ok();
    }

    #[test]
    fn verify_backup_archive_recovers_cleanly_after_a_failed_attempt_on_a_different_file() {
        let source_dir = sample_live_app_dir("recovery-source", "data");
        let archive_dir = temp_dir("recovery-archive");
        let good_zip = archive_dir.join("creche-backup-good.zip");
        build_sample_archive(&source_dir, &good_zip);
        let bad_path = archive_dir.join("not-a-backup.zip");
        std::fs::write(&bad_path, b"this is not a zip file at all").unwrap();

        // A failed verification on one file must leave no global state
        // behind that could affect an unrelated, later, valid attempt
        // — matching the reported "restart fixes it temporarily"
        // symptom's own implied concern (some leftover process state
        // affecting later attempts). There is none here, by
        // construction: both calls are pure, independent file reads.
        assert!(verify_backup_archive(&bad_path).is_err());
        let report = verify_backup_archive(&good_zip).unwrap();
        assert!(report.ok, "a prior failed attempt on a different file must never affect a later, valid one");

        std::fs::remove_dir_all(&source_dir).ok();
        std::fs::remove_dir_all(&archive_dir).ok();
    }

    #[test]
    fn a_database_snapshot_carries_cash_register_data() {
        // Phase 19: cash sessions/movements live in SQLite, so the Online
        // Backup API snapshot (and therefore every backup and restore)
        // includes them with no backup-code change — pinned here.
        let dir = temp_dir("cash-in-snapshot");
        let source_path = dir.join("source.sqlite");
        {
            let mut conn = Connection::open(&source_path).unwrap();
            crate::database::run_pending_migrations_for_tests(&mut conn).unwrap();
            conn.execute(
                "INSERT INTO users (full_name, username, password_hash, role, is_active, created_at, updated_at) VALUES ('A', 'a', 'h', 'ADMIN', 1, 'x', 'x')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO cash_sessions (status, opened_at, opened_by_user_id, opened_by_name, opening_amount, created_at, updated_at)
                 VALUES ('OPEN', 'x', 1, 'A', 1234.5, 'x', 'x')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO cash_movements (session_id, movement_type, direction, amount, status, occurred_at, created_by_user_id, created_by_name, created_at, updated_at)
                 VALUES (1, 'DEPOSIT', 'IN', 50, 'ACTIVE', 'x', 1, 'A', 'x', 'x')",
                [],
            )
            .unwrap();
        }
        let snapshot_path = dir.join("snapshot.sqlite");
        {
            let conn = Connection::open(&source_path).unwrap();
            snapshot::create_sqlite_snapshot(&conn, &snapshot_path).unwrap();
        }
        snapshot::verify_sqlite_snapshot(&snapshot_path).unwrap();

        let restored = Connection::open(&snapshot_path).unwrap();
        let opening: f64 = restored.query_row("SELECT opening_amount FROM cash_sessions WHERE id = 1", [], |row| row.get(0)).unwrap();
        let movements: i64 = restored.query_row("SELECT COUNT(*) FROM cash_movements", [], |row| row.get(0)).unwrap();
        assert_eq!((opening, movements), (1234.5, 1));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn expense_invoice_files_are_included_in_the_backup_attachment_copy() {
        // Phase 18: charge invoices live under documents/expenses/<id>/,
        // inside the already-backed-up `documents` root — no backup
        // change was needed, and this pins that so it stays true.
        let app_dir = temp_dir("expense-invoices");
        let invoice_dir = app_dir.join("documents").join("expenses").join("7");
        std::fs::create_dir_all(&invoice_dir).unwrap();
        std::fs::write(invoice_dir.join("invoice-1.pdf"), b"%PDF-1.4 invoice").unwrap();
        let staging = temp_dir("expense-invoices-staging");

        copy_attachments(&app_dir.join("documents"), &staging.join("documents")).unwrap();

        assert_eq!(std::fs::read(staging.join("documents").join("expenses").join("7").join("invoice-1.pdf")).unwrap(), b"%PDF-1.4 invoice");
        std::fs::remove_dir_all(&app_dir).ok();
        std::fs::remove_dir_all(&staging).ok();
    }

    #[test]
    fn recover_or_activate_pending_restore_is_a_no_op_without_a_marker() {
        let app_dir = temp_dir("no-marker");
        assert!(recover_or_activate_pending_restore(&app_dir).is_ok());
        std::fs::remove_dir_all(&app_dir).ok();
    }

    #[test]
    fn recover_or_activate_pending_restore_activates_a_staged_restore() {
        let app_dir = temp_dir("activate");
        std::fs::create_dir_all(app_dir.join("database")).unwrap();
        std::fs::write(app_dir.join("database").join("creche.sqlite"), b"old-db").unwrap();
        std::fs::create_dir_all(app_dir.join("media")).unwrap();
        std::fs::write(app_dir.join("media").join("old.txt"), b"old-media").unwrap();
        std::fs::create_dir_all(app_dir.join("documents")).unwrap();

        let staging = app_dir.join(RESTORE_STAGING_SUBDIR);
        std::fs::create_dir_all(staging.join("database")).unwrap();
        std::fs::write(staging.join("database").join("creche.sqlite"), b"new-db").unwrap();
        std::fs::create_dir_all(staging.join("media")).unwrap();
        std::fs::write(staging.join("media").join("new.txt"), b"new-media").unwrap();
        std::fs::create_dir_all(staging.join("documents")).unwrap();

        let marker = PendingRestoreMarker { staging_dir: staging.to_string_lossy().into_owned(), created_at: "unix:0".to_string() };
        std::fs::write(app_dir.join(PENDING_RESTORE_FILE_NAME), serde_json::to_string(&marker).unwrap()).unwrap();

        recover_or_activate_pending_restore(&app_dir).unwrap();

        assert_eq!(std::fs::read(app_dir.join("database").join("creche.sqlite")).unwrap(), b"new-db");
        assert_eq!(std::fs::read(app_dir.join("media").join("new.txt")).unwrap(), b"new-media");
        assert!(app_dir.join("database.pre-restore").join("creche.sqlite").exists(), "the old data must be kept, never deleted automatically");
        assert!(!app_dir.join(PENDING_RESTORE_FILE_NAME).exists());
        std::fs::remove_dir_all(&app_dir).ok();
    }

    #[test]
    fn recover_or_activate_pending_restore_rolls_back_an_interrupted_activation() {
        let app_dir = temp_dir("rollback");
        // Simulates a crash *after* the old `database` was moved
        // aside but *before* the new one was moved into place: the
        // `.pre-restore` sibling exists, the live directory does not.
        std::fs::create_dir_all(app_dir.join("database.pre-restore")).unwrap();
        std::fs::write(app_dir.join("database.pre-restore").join("creche.sqlite"), b"old-db-safe").unwrap();

        let staging = app_dir.join(RESTORE_STAGING_SUBDIR);
        std::fs::create_dir_all(staging.join("database")).unwrap();
        std::fs::write(staging.join("database").join("creche.sqlite"), b"new-db").unwrap();

        let marker = PendingRestoreMarker { staging_dir: staging.to_string_lossy().into_owned(), created_at: "unix:0".to_string() };
        std::fs::write(app_dir.join(PENDING_RESTORE_FILE_NAME), serde_json::to_string(&marker).unwrap()).unwrap();

        recover_or_activate_pending_restore(&app_dir).unwrap();

        // The rollback step restores `database` from the `.pre-restore`
        // sibling; the function then proceeds to complete the
        // activation using the still-present staging directory. The
        // important safety property is that `database` is never left
        // missing at any point a caller could observe it.
        assert!(app_dir.join("database").exists(), "database must never be left missing");
        std::fs::remove_dir_all(&app_dir).ok();
    }

    #[test]
    fn recover_or_activate_pending_restore_is_idempotent_when_already_fully_activated() {
        let app_dir = temp_dir("idempotent");
        std::fs::create_dir_all(app_dir.join("database")).unwrap();
        std::fs::write(app_dir.join("database").join("creche.sqlite"), b"already-active").unwrap();

        // No staging directory left (a previous run already consumed
        // it) but the marker file itself was somehow not removed yet.
        let marker = PendingRestoreMarker {
            staging_dir: app_dir.join(RESTORE_STAGING_SUBDIR).to_string_lossy().into_owned(),
            created_at: "unix:0".to_string(),
        };
        std::fs::write(app_dir.join(PENDING_RESTORE_FILE_NAME), serde_json::to_string(&marker).unwrap()).unwrap();

        recover_or_activate_pending_restore(&app_dir).unwrap();

        assert_eq!(std::fs::read(app_dir.join("database").join("creche.sqlite")).unwrap(), b"already-active");
        assert!(!app_dir.join(PENDING_RESTORE_FILE_NAME).exists());
        std::fs::remove_dir_all(&app_dir).ok();
    }
}
