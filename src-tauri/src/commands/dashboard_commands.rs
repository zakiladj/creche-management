use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::dashboard::DashboardStats;
use crate::models::permission::Module;
use crate::services::child_service;

use super::child_commands::lock_connection;

/// Returns the aggregate counts shown on the Dashboard (Step 8.2.1).
/// Every field is children-derived (no Finance/Employee data here —
/// confirmed by inspecting `DashboardStats` before deciding this gate),
/// so `Module::Children` `VIEW` is the correct, sufficient protection.
#[tauri::command]
pub(crate) fn get_dashboard_stats(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<DashboardStats, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Children)?;
    child_service::get_dashboard_stats(&conn)
}
