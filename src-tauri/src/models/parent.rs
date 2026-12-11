use serde::{Deserialize, Serialize};

/// Domain model mirroring the `parents` table (see migration 0004).
/// Database-foundation only (Step 9.2): nothing constructs this yet — the
/// repository layer that will is a later step.
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Parent {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub profession: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}
