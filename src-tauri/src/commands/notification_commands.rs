use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::notification::Notification;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::notification_service::{self, ListNotificationsInput, RefreshNotificationsResult};

use super::child_commands::lock_connection;

/// Read-only. Backs the Notifications page's own list/filters.
#[tauri::command]
pub(crate) fn list_notifications_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListNotificationsInput) -> Result<PagedResult<Notification>, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_view(&auth, &conn, Module::Notifications)?;
    notification_service::list_notifications(&conn, &current, input)
}

/// Read-only. Backs the header/sidebar unread badge — a dedicated
/// `COUNT` query, never derived from a full list fetch.
#[tauri::command]
pub(crate) fn get_unread_notification_count_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<i64, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_view(&auth, &conn, Module::Notifications)?;
    notification_service::get_unread_notification_count(&conn, &current)
}

#[tauri::command]
pub(crate) fn mark_notification_read_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Notification, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Notifications)?;
    notification_service::mark_notification_read(&conn, id)
}

#[tauri::command]
pub(crate) fn mark_all_notifications_read_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<usize, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Notifications)?;
    notification_service::mark_all_notifications_read(&conn)
}

#[tauri::command]
pub(crate) fn dismiss_notification_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Notification, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Notifications)?;
    notification_service::dismiss_notification(&conn, id)
}

/// Synchronizes notification instances against current domain
/// conditions — triggered only by an explicit call (Notifications
/// page load, manual "Actualiser"), never a background loop.
#[tauri::command]
pub(crate) fn refresh_notifications_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<RefreshNotificationsResult, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_manage(&auth, &conn, Module::Notifications)?;
    notification_service::refresh_notifications(&conn)
}
