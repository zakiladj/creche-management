//! Domain model for the Weekly Class Scheduling Foundation (Phase
//! 13.1) — mirrors the `schedule_entries` table (migration 0014) 1:1.
//! See that migration's own doc comment for the full reasoning behind
//! storing actual dates, `HH:MM` text times, and a mandatory
//! `employee_id`.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ScheduleEntry {
    pub id: i64,
    pub class_id: i64,
    pub employee_id: i64,
    pub activity_name: String,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub schedule_date: String,
    /// Zero-padded 24-hour `HH:MM`.
    pub start_time: String,
    /// Zero-padded 24-hour `HH:MM`.
    pub end_time: String,
    pub note: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub created_by: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub updated_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// One `schedule_entries` row enriched with its class's and
/// employee's display name — the read-model the weekly view actually
/// renders (never the frontend resolving two more ids itself, the
/// same "resolve the join server-side" precedent every other list in
/// this project follows). Names always reflect the class/employee's
/// *current* name — no historical snapshot is taken (see migration
/// 0014's own doc comment; a disclosed limitation, not a bug).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ScheduleEntryRow {
    pub id: i64,
    pub class_id: i64,
    pub class_name: String,
    pub employee_id: i64,
    pub employee_first_name: String,
    pub employee_last_name: String,
    pub activity_name: String,
    pub schedule_date: String,
    pub start_time: String,
    pub end_time: String,
    pub note: Option<String>,
}
