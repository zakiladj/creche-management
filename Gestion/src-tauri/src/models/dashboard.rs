use serde::Serialize;

/// Aggregate counts shown on the Dashboard (Step 8.2.1). All three fields
/// are derived from the `children` table — there is no dedicated
/// `dashboard` table, this is a read-only projection.
///
/// There is deliberately no `groups_count` field here: `children.group_name`
/// is a free-text column (no `groups` table exists yet), so counting
/// distinct values would not be a real "number of groups" and would be
/// misleading to present as one. The Dashboard keeps its own hardcoded
/// placeholder for that stat card until a real Groups module exists.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardStats {
    pub total_children: i64,
    pub active_children: i64,
    pub new_registrations: i64,
}
