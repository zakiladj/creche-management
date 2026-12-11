use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `backup_settings` table (migration 0018)
/// — a genuine singleton (`id` is always `1`), the same pattern
/// `CrecheSettings` already established. Always exists (the migration
/// itself seeds the one row), so this is never wrapped in `Option` the
/// way `CrecheSettings` is.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupSettings {
    pub id: i64,
    pub auto_backup_enabled: bool,
    pub local_destination_path: Option<String>,
    pub usb_destination_path: Option<String>,
    /// A small random token written to the USB destination's own
    /// identity marker file the first time it is configured — present
    /// so a later backup can detect "a different drive is now mounted
    /// at this same path" (see `backup_service::destination`) rather
    /// than silently writing into the wrong place. Never shown in the
    /// UI; purely an internal consistency check.
    pub usb_identity_token: Option<String>,
    /// RFC3339 UTC timestamp of the last *successful* local backup —
    /// never the last *attempted* one. `None` if no local backup has
    /// ever succeeded.
    pub last_local_backup_at: Option<String>,
    /// Same as `last_local_backup_at`, for the USB copy.
    pub last_usb_backup_at: Option<String>,
    /// `true` when a local backup has succeeded but its USB copy
    /// could not be made (drive disconnected, unwritable, …) — the
    /// next backup attempt retries the USB copy from that same,
    /// already-verified local archive instead of generating a new one.
    pub usb_pending: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Which kind of trigger started a `backup_runs` row — never a third
/// value; the UI shows this so the user can tell their own manual
/// backups apart from the automatic weekly ones in the history list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum BackupRunKind {
    Manual,
    Scheduled,
}

impl BackupRunKind {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            BackupRunKind::Manual => "MANUAL",
            BackupRunKind::Scheduled => "SCHEDULED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "MANUAL" => Ok(BackupRunKind::Manual),
            "SCHEDULED" => Ok(BackupRunKind::Scheduled),
            other => Err(format!("invalid backup run kind '{other}'")),
        }
    }
}

impl ToSql for BackupRunKind {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for BackupRunKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        BackupRunKind::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// The local leg's own status — `Running` the moment a row is
/// inserted, `Interrupted` only ever set by the startup recovery sweep
/// (`backup_repository::mark_interrupted_runs`) for a row left
/// `Running` across an application restart (a crash/forced shutdown
/// mid-backup), never set by the backup process itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum BackupLocalStatus {
    Running,
    Success,
    Failed,
    Interrupted,
}

impl BackupLocalStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            BackupLocalStatus::Running => "RUNNING",
            BackupLocalStatus::Success => "SUCCESS",
            BackupLocalStatus::Failed => "FAILED",
            BackupLocalStatus::Interrupted => "INTERRUPTED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "RUNNING" => Ok(BackupLocalStatus::Running),
            "SUCCESS" => Ok(BackupLocalStatus::Success),
            "FAILED" => Ok(BackupLocalStatus::Failed),
            "INTERRUPTED" => Ok(BackupLocalStatus::Interrupted),
            other => Err(format!("invalid backup local status '{other}'")),
        }
    }
}

impl ToSql for BackupLocalStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for BackupLocalStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        BackupLocalStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// The USB leg's own status, independent of the local leg's —
/// `NotApplicable` when no USB destination is configured at all,
/// `Pending` when a local backup succeeded but the USB copy could not
/// be made yet (see `BackupSettings::usb_pending`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum BackupUsbStatus {
    NotApplicable,
    Pending,
    Success,
    Failed,
}

impl BackupUsbStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            BackupUsbStatus::NotApplicable => "NOT_APPLICABLE",
            BackupUsbStatus::Pending => "PENDING",
            BackupUsbStatus::Success => "SUCCESS",
            BackupUsbStatus::Failed => "FAILED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "NOT_APPLICABLE" => Ok(BackupUsbStatus::NotApplicable),
            "PENDING" => Ok(BackupUsbStatus::Pending),
            "SUCCESS" => Ok(BackupUsbStatus::Success),
            "FAILED" => Ok(BackupUsbStatus::Failed),
            other => Err(format!("invalid backup usb status '{other}'")),
        }
    }
}

impl ToSql for BackupUsbStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for BackupUsbStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        BackupUsbStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// Domain model mirroring one `backup_runs` row (migration 0018) — one
/// attempted backup, local and USB legs tracked independently. Never
/// deleted, only ever updated in place as each leg finishes (unlike
/// `AuditLog`, this table is not append-only — "update this run's own
/// outcome" is exactly its job).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupRun {
    pub id: i64,
    pub kind: BackupRunKind,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub local_status: BackupLocalStatus,
    pub local_archive_path: Option<String>,
    pub local_archive_sha256: Option<String>,
    pub local_error: Option<String>,
    pub usb_status: BackupUsbStatus,
    pub usb_archive_path: Option<String>,
    pub usb_archive_sha256: Option<String>,
    pub usb_error: Option<String>,
    pub created_at: String,
}
