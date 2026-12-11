use serde::{Deserialize, Serialize};

/// Domain model mirroring the `creche_settings` table (migration 0010,
/// Phase 10.5). A singleton — always the one row at id `1` (see
/// `creche_settings_repository::SETTINGS_ID`) — the establishment's own
/// identity, replacing the hardcoded `CRECHE_INFO` constant the
/// payment receipt PDF previously read from directly.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct CrecheSettings {
    pub id: i64,
    pub name: String,
    /// Absolute path to a resized/re-encoded JPEG on disk (mirrors
    /// `employees.photo_path` exactly, rule 33/57/58) — never a SQLite
    /// BLOB, never part of the general save input; set only via its
    /// own dedicated command after the file has actually been copied.
    pub logo_path: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub registration_number: Option<String>,
    pub director_name: Option<String>,
    pub description: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}
