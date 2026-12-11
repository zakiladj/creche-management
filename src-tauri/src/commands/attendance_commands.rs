use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::attendance::{AttendanceRecord, BarcodeScanOutcome, BarcodeScanResult, ChildAttendanceRow};
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::attendance_service::{
    self, CreateAttendanceInput, ListAttendanceInput, UpdateAttendanceInput,
};

use super::child_commands::lock_connection;

fn attendance_label(row: &ChildAttendanceRow) -> String {
    format!("{} {}", row.child_first_name, row.child_last_name)
}

/// Pure decision: which audit action (if any) a given barcode scan
/// outcome deserves. `None` for the two idempotent/no-op outcomes —
/// extracted as its own small, directly-testable function (no
/// database/connection needed) specifically so the "idempotent scans
/// never create duplicate audit noise" rule has a unit test that does
/// not depend on exercising the full attendance state machine.
fn audit_action_for_barcode_outcome(outcome: BarcodeScanOutcome) -> Option<AuditAction> {
    match outcome {
        BarcodeScanOutcome::CheckedIn => Some(AuditAction::AttendanceCheckIn),
        BarcodeScanOutcome::CheckedOut => Some(AuditAction::AttendanceCheckOut),
        BarcodeScanOutcome::AlreadyCheckedIn | BarcodeScanOutcome::AlreadyCheckedOut => None,
    }
}

#[tauri::command]
pub(crate) fn create_attendance_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CreateAttendanceInput) -> Result<ChildAttendanceRow, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Attendance)?;
    let row = attendance_service::create_attendance(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::AttendanceCreated, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(row.id), Some(attendance_label(&row)), Some(row.status.as_str().to_string()))?;
    Ok(row)
}

#[tauri::command]
pub(crate) fn update_attendance_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateAttendanceInput,
) -> Result<ChildAttendanceRow, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Attendance)?;
    let row = attendance_service::update_attendance(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::AttendanceUpdated, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(row.id), Some(attendance_label(&row)), Some(row.status.as_str().to_string()))?;
    Ok(row)
}

#[tauri::command]
pub(crate) fn list_attendance_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListAttendanceInput) -> Result<PagedResult<ChildAttendanceRow>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Attendance)?;
    attendance_service::list_attendance(&conn, input)
}

#[tauri::command]
pub(crate) fn get_child_attendance_history_command(state: State<'_, DbState>, auth: State<'_, AuthState>, child_id: i64) -> Result<Vec<AttendanceRecord>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Attendance)?;
    attendance_service::get_child_attendance_history(&conn, child_id)
}

/// A barcode scan creates or advances an attendance record (check-in or
/// check-out) — a mutation, even though the frontend's "Scanner Mode"
/// feels like a lightweight read. Requires `MANAGE`, the same as the
/// manual-entry commands above. **Only a genuine state transition is
/// audited** (`CheckedIn`/`CheckedOut`) — the existing barcode state
/// machine's own idempotent outcomes (`AlreadyCheckedIn`/
/// `AlreadyCheckedOut`, Phase 11.1's own documented "re-scanning is
/// never an error" design) produce no audit entry at all, so repeated
/// scans of an already-processed child never create misleading
/// duplicate history. The scan decision logic itself is untouched —
/// this only looks at the *result* after it already happened.
#[tauri::command]
pub(crate) fn scan_child_barcode_command(state: State<'_, DbState>, auth: State<'_, AuthState>, registration_number: String) -> Result<BarcodeScanResult, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Attendance)?;
    let result = attendance_service::scan_child_barcode(&conn, &registration_number)?;

    if let Some(action) = audit_action_for_barcode_outcome(result.outcome) {
        audit_service::record_event(&conn, &current, action, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(result.row.id), Some(attendance_label(&result.row)), None)?;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_outcome_is_audited() {
        assert_eq!(audit_action_for_barcode_outcome(BarcodeScanOutcome::CheckedIn), Some(AuditAction::AttendanceCheckIn));
    }

    #[test]
    fn checked_out_outcome_is_audited() {
        assert_eq!(audit_action_for_barcode_outcome(BarcodeScanOutcome::CheckedOut), Some(AuditAction::AttendanceCheckOut));
    }

    #[test]
    fn already_checked_in_is_never_audited() {
        assert_eq!(audit_action_for_barcode_outcome(BarcodeScanOutcome::AlreadyCheckedIn), None, "an idempotent re-scan must never create a duplicate audit entry");
    }

    #[test]
    fn already_checked_out_is_never_audited() {
        assert_eq!(audit_action_for_barcode_outcome(BarcodeScanOutcome::AlreadyCheckedOut), None, "an idempotent re-scan must never create a duplicate audit entry");
    }
}
