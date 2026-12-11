//! Read-only reporting models for the Attendance Reports & Analytics
//! Foundation (Phase 12.1). Deliberately separate from
//! `models/attendance.rs`'s own mutation-facing types
//! (`NewAttendanceRecord`/`UpdatedAttendanceRecord`/`ChildAttendanceRow`)
//! even where the shape overlaps — these are read-report DTOs with a
//! different semantic purpose (analytics, never mutation), the same
//! "do not reuse mutation DTOs when read-report DTOs are semantically
//! different" instruction this phase's own spec gave explicitly.
//! Nothing here is backed by a dedicated table: every value is derived
//! live from `attendance_records` (plus `children`/`classes`/
//! `child_subscriptions`/`subscription_plans` for enrichment), the
//! same "read-projection struct, no new table" precedent
//! `DashboardStats`/`ChildSubscriptionOverviewRow`/
//! `FinancialTransactionRow`/`ChildAttendanceRow` already established.

use serde::Serialize;

use crate::models::attendance::{AttendanceMethod, AttendanceStatus};
use crate::models::subscription_plan::DayType;

/// The one canonical attendance-count/rate shape, reused by every
/// report (Daily, Class, Child, Period) so percentages are never
/// computed twice, in two different places, with two different
/// (possibly inconsistent) results. `attendance_rate` is computed
/// once, here, in
/// `attendance_report_repository::compute_attendance_rate` — never
/// re-derived on the frontend.
///
/// **Attendance rate definition** (decided after inspecting existing
/// Attendance semantics — `attendance_service::check_in_time_for_status`
/// already groups `PRESENT`/`LATE` together as "a check-in moment
/// happened" versus `ABSENT`/`EXCUSED` as "it did not"): `rate =
/// (present + late) / total`. `LATE` means the child *did* attend,
/// just not on time, so it counts toward presence; `EXCUSED` means the
/// absence has a documented justification, but the child still was
/// not physically present, so it does **not** count toward presence —
/// an excused absence is still an absence for rate purposes. `0.0`
/// when `total == 0` (never a division-by-zero panic, never a
/// fabricated 100%).
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct AttendanceSummary {
    pub total: i64,
    pub present: i64,
    pub absent: i64,
    pub late: i64,
    pub excused: i64,
    /// Percentage in `[0.0, 100.0]`.
    pub attendance_rate: f64,
}

/// One *existing* attendance record enriched for reporting display —
/// `ChildAttendanceRow`'s own shape plus `day_type`, resolved
/// historically for *that row's own date* (never the child's current
/// subscription — see
/// `attendance_report_repository::DAY_TYPE_SUBQUERY`'s own doc
/// comment). `None` when no `ACTIVE` subscription covered that
/// specific date (e.g. a gap between two subscriptions, or a child
/// never subscribed) — never fabricated. A child with no record for a
/// given date simply does not produce a row at all, the same "only
/// real rows, never a synthetic one" rule `ChildAttendanceRow` already
/// follows.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AttendanceReportRow {
    pub id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub registration_number: String,
    /// Never rendered directly as an `<img src>` (rule 66) — resolved
    /// through the existing child-scoped `get_child_photo_preview`
    /// command, same convention `ChildAttendanceRow` already follows.
    pub child_photo_path: Option<String>,
    /// The historically-stored class for this specific attendance
    /// record (migration 0012) — never the child's *current* class.
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub date: String,
    pub status: AttendanceStatus,
    pub method: AttendanceMethod,
    pub check_in_time: Option<String>,
    pub check_out_time: Option<String>,
    pub notes: Option<String>,
    pub day_type: Option<DayType>,
}

/// One class's attendance summary for a date/date-range (the Class
/// Attendance Report). `total_children_in_class` is the class's
/// *current* roster size (`child_repository::count_children_in_class`,
/// reused as-is) — shown only for administrative context, never used
/// as the denominator of `summary.attendance_rate` (which is always
/// computed from actual attendance records). For a historical date
/// range, "currently enrolled" and "who was actually in the class that
/// day" can legitimately differ — this is a known, disclosed
/// approximation, not a bug (see this module's own top-of-file note on
/// why nothing here fabricates a historical roster that was never
/// recorded).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ClassAttendanceSummary {
    pub class_id: i64,
    pub class_name: String,
    pub total_children_in_class: i64,
    pub summary: AttendanceSummary,
}

/// One child's attendance summary for a date range (the Child
/// Attendance Report). `current_class_id`/`current_class_name` are the
/// child's *current* class — shown for context only, deliberately
/// distinct from each row's own historically-stored `class_id` in the
/// accompanying `AttendanceReportRow` list. Average check-in/check-out
/// times are `None` whenever there is nothing to average (no recorded
/// check-in/check-out in range) — never fabricated; see
/// `attendance_report_repository::get_average_check_times`'s own doc
/// comment for why this average is offered for the Child report only.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ChildAttendanceSummary {
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub registration_number: String,
    pub current_class_id: Option<i64>,
    pub current_class_name: Option<String>,
    pub summary: AttendanceSummary,
    /// "HH:MM", local time — `None` if no check-in is recorded in range.
    pub average_check_in_time: Option<String>,
    /// "HH:MM", local time — `None` if no check-out is recorded in range.
    pub average_check_out_time: Option<String>,
}

/// One class's slice of a Period/Monthly Overview's optional
/// "by class" breakdown.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ClassAttendanceBreakdownRow {
    pub class_id: i64,
    pub class_name: String,
    pub summary: AttendanceSummary,
}

/// One day-type slice of a Period/Monthly Overview's optional "by
/// HALF_DAY/FULL_DAY" breakdown. `day_type: None` groups every row
/// whose historically-active subscription could not be resolved (see
/// `AttendanceReportRow::day_type`'s own doc comment) — shown as its
/// own explicit bucket, never silently dropped or merged into another.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DayTypeAttendanceBreakdownRow {
    pub day_type: Option<DayType>,
    pub summary: AttendanceSummary,
}

/// The broader Period/Monthly Overview — one summary for the whole
/// range, plus the two optional breakdowns this phase's own spec named
/// ("by class", "by HALF_DAY/FULL_DAY"). Both breakdowns are small
/// (bounded by the number of classes/day-types, never by the number of
/// attendance rows) and always included — there is no separate
/// "with_breakdowns" toggle, since computing them costs one additional
/// `GROUP BY` query each, not a per-row operation.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct PeriodAttendanceOverview {
    pub summary: AttendanceSummary,
    pub by_class: Vec<ClassAttendanceBreakdownRow>,
    pub by_day_type: Vec<DayTypeAttendanceBreakdownRow>,
}
