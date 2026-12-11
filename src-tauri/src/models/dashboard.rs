use serde::Serialize;

/// Aggregate counts shown on the Dashboard (Step 8.2.1). There is no
/// dedicated `dashboard` table — this is a read-only projection. The
/// first three fields are derived from the `children` table;
/// `groups_count` is derived from the real `classes` table (Phase 10.2's
/// Classes module, added after this struct's original three fields —
/// see `class_repository::count_classes`). This superseded the Dashboard's
/// earlier hardcoded placeholder for "Groupes", which predated the
/// Classes module entirely.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardStats {
    pub total_children: i64,
    pub active_children: i64,
    pub new_registrations: i64,
    pub groups_count: i64,
}
