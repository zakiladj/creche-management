use serde::{Deserialize, Serialize};

/// Domain model mirroring the `parent_documents` table (see migration
/// 0004). Files are stored on disk, never as a SQLite BLOB — `file_path`
/// only records where the file lives (same convention as
/// `Child::photo_path`/`Child::medical_certificate_path`). Database
/// -foundation only (Step 9.2): nothing constructs this yet — the
/// repository layer that will is a later step.
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ParentDocument {
    pub id: i64,
    pub parent_id: i64,
    pub document_type: String,
    pub file_path: String,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
}
