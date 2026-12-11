//! Read-only DTOs for the executive Dashboard (Tableau de bord).
//!
//! Every value is aggregated live in SQLite on request; nothing here is
//! stored, cached or written back. Each widget group has its own command
//! and its own permission check, so a user never receives data from a
//! module they cannot open. Definitions (documented once, here):
//!
//! - **Enfants inscrits** = children with `status = 'ACTIVE'`.
//! - **Nouvelles inscriptions** = children whose `enrollment_date` falls in
//!   the period, whatever their status afterwards (a registration that
//!   happened is still a registration).
//! - **Présents** = attendance `PRESENT` + `LATE` (rule 96) of ACTIVE
//!   children for the date; a child with no record is *not recorded*, never
//!   silently absent.
//! - **Occupation** = ACTIVE children assigned to a group ÷ the sum of all
//!   groups' capacities. (`archive_child` does not clear `class_id`, so the
//!   Groupes page — which counts every assigned child — can show more
//!   occupied places than this; the dashboard deliberately excludes
//!   non-active children.)

use serde::Serialize;

use crate::models::audit::AuditLog;
use crate::models::cash::CashSessionStatus;

/// Figures + short lists computed from `children` (CHILDREN permission).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardChildren {
    pub active_children: i64,
    pub total_children: i64,
    pub new_this_month: i64,
    pub new_previous_month: i64,
    /// ACTIVE children with no group.
    pub unassigned_active_children: i64,
    pub recent_registrations: Vec<RecentRegistration>,
    pub upcoming_birthdays: Vec<UpcomingBirthday>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct RecentRegistration {
    pub child_id: i64,
    pub first_name: String,
    pub last_name: String,
    /// ISO `YYYY-MM-DD`.
    pub enrollment_date: String,
    pub registration_number: String,
    pub group_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct UpcomingBirthday {
    pub child_id: i64,
    pub first_name: String,
    pub last_name: String,
    /// ISO date of the next occurrence (a 29 February birthday falls on
    /// 1 March in a non-leap year — SQLite's own date normalization).
    pub next_birthday: String,
    pub turning_age: i64,
    pub days_until: i64,
}

/// One point of "Évolution des inscriptions": new registrations per month.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct EnrollmentTrendPoint {
    /// `YYYY-MM`.
    pub month: String,
    pub new_registrations: i64,
    /// The current, still-incomplete month.
    pub is_current_month: bool,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct EnrollmentTrend {
    pub months: i64,
    pub points: Vec<EnrollmentTrendPoint>,
}

/// Attendance (ATTENDANCE permission).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardAttendance {
    /// Local ISO date the figures are for.
    pub date: String,
    /// ACTIVE children — the denominator.
    pub expected_children: i64,
    /// PRESENT + LATE.
    pub present: i64,
    pub late: i64,
    pub absent: i64,
    pub excused: i64,
    /// Records of ACTIVE children for the date.
    pub recorded: i64,
    /// `expected_children - recorded`, never below 0.
    pub not_recorded: i64,
    /// Monday → Sunday of the current week (Reports' convention, rule 105).
    pub week: Vec<AttendanceDay>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AttendanceDay {
    pub date: String,
    pub is_today: bool,
    pub is_future: bool,
    pub present: i64,
    pub absent: i64,
    pub excused: i64,
    pub recorded: i64,
    /// Attendance was recorded on this same weekday at least once in the
    /// previous 28 days — i.e. the crèche is evidently open that weekday.
    /// There is no opening-days setting, so this is how a closed day is
    /// told apart from a day nobody filled in.
    pub typically_open: bool,
}

/// Groups (CLASSES permission).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardGroups {
    pub groups: Vec<GroupShare>,
    pub active_children: i64,
    pub unassigned_active_children: i64,
    pub total_capacity: i64,
    /// ACTIVE children assigned to a group.
    pub occupied_places: i64,
    /// `None` when there is no group or no capacity to divide by.
    pub occupancy_percent: Option<f64>,
    pub full_groups: i64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct GroupShare {
    pub group_id: i64,
    pub name: String,
    pub children_count: i64,
    pub capacity: i64,
    pub available_places: i64,
}

/// Finance (FINANCE permission). Month figures reuse the authoritative
/// financial-report summary; the cash balance reuses the cash service.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardFinance {
    pub period_start: String,
    pub period_end: String,
    /// All revenue recorded in the period, whatever the method (not only cash).
    pub collected: f64,
    /// ACTIVE charges only (cancelled ones are excluded by the report query).
    pub expenses: f64,
    /// `collected - expenses` — the report's own `net_balance`.
    pub net_result: f64,
    pub open_cash_session: Option<DashboardCashSession>,
    /// Unpaid / partially paid, non-cancelled subscriptions.
    pub pending_payments_count: i64,
    pub pending_payments_amount: f64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardCashSession {
    pub session_id: i64,
    pub status: CashSessionStatus,
    pub theoretical_balance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum DashboardAlertKind {
    SubscriptionsExpired,
    SubscriptionsExpiringSoon,
    PaymentsPending,
    AttendanceNotRecorded,
    GroupsFull,
    BackupMissing,
    BackupStale,
    CashUnassigned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum DashboardAlertSeverity {
    Critical,
    Warning,
    Info,
}

/// One actionable item. `count` is the real number of things to act on
/// (for the backup alerts: days since the last backup, `0` when never).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardAlert {
    pub kind: DashboardAlertKind,
    pub severity: DashboardAlertSeverity,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardAlerts {
    pub items: Vec<DashboardAlert>,
}

/// Recent audit entries (ADMIN only — the audit log is admin-only).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct DashboardActivity {
    pub items: Vec<AuditLog>,
}
