use serde::{Deserialize, Serialize};

/// Bumped only if the archive's own internal shape ever changes in a
/// way that would break reading an older archive (e.g. a renamed
/// top-level entry) — never for an ordinary app/schema version change,
/// which the manifest's own `app_version`/`schema_migration_count`
/// fields already record separately.
pub(crate) const BACKUP_FORMAT_VERSION: u32 = 1;

/// One file included in the archive, with enough information to
/// verify it was extracted correctly without re-reading the whole
/// archive: `relative_path` is always a portable, forward-slash,
/// non-absolute path with no `..` component (the same shape
/// `zip::read::ZipFile::enclosed_name` already validates on read) —
/// never a Windows drive-letter or macOS home-directory absolute path,
/// so an archive created on either supported OS restores cleanly on
/// the other.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ManifestEntry {
    pub relative_path: String,
    pub size: u64,
    pub sha256: String,
}

/// Embedded as `manifest.json` at the root of every backup archive —
/// the one thing read *before* trusting anything else inside it.
/// `schema_migration_count` is this application's own migration
/// count at the moment the backup was taken (currently 18) — restore
/// compares it against the *current* build's own known migration
/// count (`database::migrations::count()`) to refuse restoring an
/// archive made by a newer application version than the one currently
/// running (an older build cannot know how to safely bring forward a
/// schema it was never written against); restoring an *older*
/// archive is always safe, since the normal startup migration runner
/// brings any older schema forward automatically, the same way it
/// already does for any pre-existing installation's database file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupManifest {
    pub format_version: u32,
    pub app_version: String,
    pub schema_migration_count: i64,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    pub entries: Vec<ManifestEntry>,
}

impl BackupManifest {
    pub(crate) fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|err| err.to_string())
    }

    pub(crate) fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|err| err.to_string())
    }
}
