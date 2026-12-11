use serde::{Deserialize, Serialize};

/// Domain model mirroring the `classes` table (see migration 0007).
/// `level` stays plain `String` — deliberately not a Rust enum like
/// `EmployeeType`/`EmployeeStatus` — since the request that introduced
/// this table gave "Petite section"/"Moyenne section"/"Grande section"/
/// "TAHDIRI" as *examples*, not a closed list (same reasoning already
/// applied to `child_parents.relation`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Class {
    pub id: i64,
    pub teacher_id: i64,
    pub name: String,
    pub level: String,
    pub capacity: i64,
    pub description: Option<String>,
    pub school_year: String,
    /// Placeholder for a future multi-user/auth phase — this project
    /// has no user/login system yet, so this is always `None` today.
    pub created_by: Option<String>,
    /// Same placeholder as `created_by`.
    pub updated_by: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// A `Class` plus its computed capacity statistics — never stored,
/// always calculated on read (this phase's own "do not store
/// place_disponible permanently" instruction). `children_count` is
/// always `0` today: there is no child↔class assignment mechanism yet
/// (explicitly out of scope for Phase 10.2). See
/// `class_service::count_children_in_class` for the one seam a future
/// phase will change to a real query.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ClassWithStats {
    #[serde(flatten)]
    pub class: Class,
    pub children_count: i64,
    pub available_places: i64,
}
