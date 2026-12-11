//! Tauri commands for the executive Dashboard. One read-only command per
//! widget group, each gated by the permission of the module its data comes
//! from — there is deliberately no single "everything" endpoint, so a
//! restricted user can never receive another module's figures through the
//! dashboard. Nothing here mutates.
use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::dashboard_overview::{
    DashboardActivity, DashboardAlerts, DashboardAttendance, DashboardChildren, DashboardFinance, DashboardGroups, EnrollmentTrend,
};
use crate::models::permission::Module;
use crate::services::dashboard_overview_service::{self, AlertAccess};

use super::child_commands::lock_connection;

#[tauri::command]
pub(crate) fn get_dashboard_children_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardChildren, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    dashboard_overview_service::get_children_overview(&conn)
}

#[tauri::command]
pub(crate) fn get_dashboard_enrollment_trend_command(state: State<'_, DbState>, auth: State<'_, AuthState>, months: i64) -> Result<EnrollmentTrend, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    dashboard_overview_service::get_enrollment_trend(&conn, months)
}

#[tauri::command]
pub(crate) fn get_dashboard_attendance_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardAttendance, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Attendance)?;
    dashboard_overview_service::get_attendance_overview(&conn)
}

#[tauri::command]
pub(crate) fn get_dashboard_groups_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardGroups, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Classes)?;
    dashboard_overview_service::get_groups_overview(&conn)
}

#[tauri::command]
pub(crate) fn get_dashboard_finance_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardFinance, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    dashboard_overview_service::get_finance_overview(&conn)
}

/// Any signed-in user may ask; each alert source is included only when
/// the caller can view that source's module.
#[tauri::command]
pub(crate) fn get_dashboard_alerts_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardAlerts, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_authenticated(&auth, &conn)?;
    let can_view = |module: Module| -> Result<bool, AppError> {
        match auth::require_view(&auth, &conn, module) {
            Ok(_) => Ok(true),
            Err(AppError::Forbidden(_)) => Ok(false),
            Err(other) => Err(other),
        }
    };
    let access = AlertAccess {
        subscriptions: can_view(Module::Subscriptions)?,
        finance: can_view(Module::Finance)?,
        attendance: can_view(Module::Attendance)?,
        classes: can_view(Module::Classes)?,
        settings: can_view(Module::Settings)?,
    };
    dashboard_overview_service::get_alerts(&conn, access)
}

/// ADMIN only — the audit log it reads is admin-only (rule 155).
#[tauri::command]
pub(crate) fn get_dashboard_activity_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardActivity, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_admin(&auth, &conn)?;
    dashboard_overview_service::get_recent_activity(&conn)
}
