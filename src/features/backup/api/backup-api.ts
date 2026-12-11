import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type { BackupRun, BackupSettings, BackupStatus, BackupVerificationReport, UpdateBackupSettingsInput } from "../types/backup";

/**
 * Centralized Tauri bridge for the Backup & Restore feature (Phase
 * 17). UI components must never call `invoke()` directly — they go
 * through functions here instead, mirroring every other feature's
 * own `*-api.ts` module exactly.
 */

/** Everything the "Sauvegarde et restauration" section needs to render, in one call. */
export function getBackupStatus(): Promise<BackupStatus> {
  return invoke<BackupStatus>("get_backup_status_command");
}

/** Validates and saves the user's own backup configuration. Never triggers a backup itself. */
export function updateBackupSettings(input: UpdateBackupSettingsInput): Promise<BackupSettings> {
  return invoke<BackupSettings>("update_backup_settings_command", { input });
}

/** "Créer une sauvegarde maintenant" — a manual backup, sharing the exact same engine the weekly scheduler uses. */
export function createBackup(): Promise<BackupRun> {
  return invoke<BackupRun>("create_backup_command");
}

/** Reads and hash-verifies an archive without extracting anything — "Vérifier une sauvegarde," and the first of the two explicit restore steps. */
export function verifyBackupArchive(archivePath: string): Promise<BackupVerificationReport> {
  return invoke<BackupVerificationReport>("verify_backup_archive_command", { archivePath });
}

/**
 * Stages an already-verified archive for restoration — the actual
 * data swap happens only on the *next* application restart (see
 * `restartApp` below), never while the application is still running.
 */
export function stageRestore(archivePath: string): Promise<void> {
  return invoke<void>("stage_restore_command", { archivePath });
}

/** Cleanly relaunches the application so a staged restore can be activated at the next startup. */
export function restartApp(): Promise<void> {
  return invoke<void>("restart_app_command");
}

/**
 * Opens the native OS folder picker. Returns the picked absolute
 * path, or `null` if the user cancelled — the frontend never invents
 * or edits a filesystem path itself, same convention as
 * `children-api.ts::selectPhotoFile` (which picks a *file*; this is
 * this feature's own first use of `directory: true`).
 */
export async function selectBackupDestinationFolder(): Promise<string | null> {
  const selected = await open({ directory: true, multiple: false });
  return typeof selected === "string" ? selected : null;
}

/**
 * Opens the native OS file picker restricted to `.zip` files — used
 * by "Restaurer une sauvegarde" to pick the archive to verify/restore.
 */
export async function selectBackupArchiveFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Sauvegarde Creche Manager", extensions: ["zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}
