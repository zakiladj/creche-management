/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/backup.rs and
 * src-tauri/src/services/backup_service.rs). Field names are
 * snake_case on purpose — same convention as `types/subscription.ts`.
 */

export type BackupRunKind = "MANUAL" | "SCHEDULED";

export type BackupLocalStatus = "RUNNING" | "SUCCESS" | "FAILED" | "INTERRUPTED";

export type BackupUsbStatus = "NOT_APPLICABLE" | "PENDING" | "SUCCESS" | "FAILED";

export interface BackupSettings {
  id: number;
  auto_backup_enabled: boolean;
  local_destination_path: string | null;
  usb_destination_path: string | null;
  usb_identity_token: string | null;
  /** RFC3339 UTC timestamp, or `null` if no local backup has ever succeeded. */
  last_local_backup_at: string | null;
  /** RFC3339 UTC timestamp, or `null` if no USB copy has ever succeeded. */
  last_usb_backup_at: string | null;
  usb_pending: boolean;
  created_at: string;
  updated_at: string;
}

export interface BackupRun {
  id: number;
  kind: BackupRunKind;
  /** RFC3339 UTC timestamp. */
  started_at: string;
  /** RFC3339 UTC timestamp, or `null` while still running. */
  finished_at: string | null;
  local_status: BackupLocalStatus;
  local_archive_path: string | null;
  local_archive_sha256: string | null;
  local_error: string | null;
  usb_status: BackupUsbStatus;
  usb_archive_path: string | null;
  usb_archive_sha256: string | null;
  usb_error: string | null;
  created_at: string;
}

/** Matches `BackupStatus` in services/backup_service.rs — everything the Settings section needs in one call. */
export interface BackupStatus {
  settings: BackupSettings;
  latest_run: BackupRun | null;
  /** RFC3339 UTC timestamp, or `null` when auto-backup is disabled. */
  next_due_at: string | null;
  history: BackupRun[];
  /**
   * Free space remaining at the configured destination, in bytes —
   * `null` when no destination is configured, or when the
   * underlying OS call failed (purely informational; never blocks
   * anything).
   */
  local_destination_available_bytes: number | null;
  usb_destination_available_bytes: number | null;
}

/** Matches `UpdateBackupSettingsApiInput` in commands/backup_commands.rs. */
export interface UpdateBackupSettingsInput {
  auto_backup_enabled: boolean;
  local_destination_path: string | null;
  usb_destination_path: string | null;
}

/** One manifest entry — matches `ManifestEntry` in the backup manifest module. */
export interface BackupManifestEntry {
  relative_path: string;
  size: number;
  sha256: string;
}

/** Matches `BackupManifest`. */
export interface BackupManifest {
  format_version: number;
  app_version: string;
  schema_migration_count: number;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  entries: BackupManifestEntry[];
}

/** Matches `VerificationReport` — the result of inspecting an archive before restoring it. */
export interface BackupVerificationReport {
  manifest: BackupManifest;
  ok: boolean;
  problems: string[];
  total_size: number;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface BackupApiError {
  kind: "Validation" | "NotFound" | "Database" | "Unauthenticated" | "Forbidden";
  message: string;
}
