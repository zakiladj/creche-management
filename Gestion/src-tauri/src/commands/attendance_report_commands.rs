use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::attendance_report::{
    AttendanceReportRow, AttendanceSummary, ChildAttendanceSummary, ClassAttendanceSummary, PeriodAttendanceOverview,
};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::attendance_report_service::{
    self, AttendanceReportFilterInput, AttendanceReportListInput, ChildAttendanceSummaryInput,
    ClassAttendanceSummaryInput, PeriodAttendanceOverviewInput,
};

use super::child_commands::lock_connection;

/// Every command in this file requires BOTH `Module::Reports` and
/// `Module::Attendance` `VIEW` — the "Reports Security" rule this
/// phase's own brief named explicitly: Reports access alone must never
/// expose a source domain's data to someone who lacks that domain's
/// own permission.
fn require_attendance_report_access(auth: &State<'_, AuthState>, conn: &rusqlite::Connection) -> Result<(), AppError> {
    auth::require_view(auth, conn, Module::Reports)?;
    auth::require_view(auth, conn, Module::Attendance)?;
    Ok(())
}

/// Read-only. Backs the Daily/Class/Period reports' own top-level stat
/// cards.
#[tauri::command]
pub(crate) fn get_attendance_summary_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: AttendanceReportFilterInput,
) -> Result<AttendanceSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_attendance_report_access(&auth, &conn)?;
    attendance_report_service::get_attendance_summary(&conn, input)
}

/// Read-only. Backs every report's own paginated detail table.
#[tauri::command]
pub(crate) fn list_attendance_report_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: AttendanceReportListInput,
) -> Result<PagedResult<AttendanceReportRow>, AppError> {
    let conn = lock_connection(&state)?;
    require_attendance_report_access(&auth, &conn)?;
    attendance_report_service::list_attendance_report(&conn, input)
}

/// Read-only. Backs the Class Attendance Report's summary cards.
#[tauri::command]
pub(crate) fn get_class_attendance_summary_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ClassAttendanceSummaryInput,
) -> Result<ClassAttendanceSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_attendance_report_access(&auth, &conn)?;
    attendance_report_service::get_class_attendance_summary(&conn, input)
}

/// Read-only. Backs the Child Attendance Report's summary cards.
#[tauri::command]
pub(crate) fn get_child_attendance_summary_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ChildAttendanceSummaryInput,
) -> Result<ChildAttendanceSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_attendance_report_access(&auth, &conn)?;
    attendance_report_service::get_child_attendance_summary(&conn, input)
}

/// Read-only. Backs the Period/Monthly Overview.
#[tauri::command]
pub(crate) fn get_period_attendance_overview_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: PeriodAttendanceOverviewInput,
) -> Result<PeriodAttendanceOverview, AppError> {
    let conn = lock_connection(&state)?;
    require_attendance_report_access(&auth, &conn)?;
    attendance_report_service::get_period_attendance_overview(&conn, input)
}
