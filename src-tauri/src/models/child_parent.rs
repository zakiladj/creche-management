use serde::{Deserialize, Serialize};

/// Domain model mirroring the `child_parents` table (see migration 0004):
/// the join table linking a child to a parent/guardian.
///
/// `relation` is deliberately plain `String`, not a Rust enum like
/// `Gender`/`ChildStatus` in `models/child.rs` — the migration that
/// created this table left it as unconstrained `TEXT` on purpose
/// ("Father"/"Mother"/"Guardian" were given as examples, not a closed
/// list), so the model follows that same decision rather than locking in
/// a fixed set of variants here. A future service layer can validate it.
///
/// Database-foundation only (Step 9.2): nothing constructs this yet — the
/// repository layer that will is a later step.
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ChildParent {
    pub id: i64,
    pub child_id: i64,
    pub parent_id: i64,
    pub relation: String,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
}
