//! Tauri commands for Cash Register Management (Phase 19). Thin: lock the
//! connection, authorize through the existing `FINANCE` permission
//! (`VIEW` reads, `MANAGE` mutates — no new permission module), delegate
//! to `cash_service`, which audits its own mutations inside the same
//! database transaction.
use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::cash::{CashMovement, CashSession, UnassignedCashSummary};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::cash_service::{
    self, CloseCashSessionInput, CreateManualMovementInput, ListCashMovementsInput, ListCashSessionsInput, OpenCashSessionInput,
};

use super::child_commands::lock_connection;

#[tauri::command]
pub(crate) fn get_current_cash_session_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Option<CashSession>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    cash_service::get_current_session(&conn)
}

#[tauri::command]
pub(crate) fn get_cash_session_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<CashSession, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    cash_service::get_session(&conn, id)
}

#[tauri::command]
pub(crate) fn list_cash_sessions_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListCashSessionsInput) -> Result<PagedResult<CashSession>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    cash_service::list_sessions(&conn, input)
}

#[tauri::command]
pub(crate) fn list_cash_movements_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListCashMovementsInput) -> Result<PagedResult<CashMovement>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    cash_service::list_movements(&conn, input)
}

#[tauri::command]
pub(crate) fn list_unassigned_cash_transactions_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<UnassignedCashSummary, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    cash_service::list_unassigned(&conn)
}

#[tauri::command]
pub(crate) fn open_cash_session_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: OpenCashSessionInput) -> Result<CashSession, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    cash_service::open_session(&conn, &current, input)
}

#[tauri::command]
pub(crate) fn close_cash_session_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CloseCashSessionInput) -> Result<CashSession, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    cash_service::close_session(&conn, &current, input)
}

#[tauri::command]
pub(crate) fn create_manual_cash_movement_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CreateManualMovementInput) -> Result<CashMovement, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    cash_service::create_manual_movement(&conn, &current, input)
}

#[tauri::command]
pub(crate) fn cancel_cash_movement_command(state: State<'_, DbState>, auth: State<'_, AuthState>, movement_id: i64, reason: Option<String>) -> Result<CashMovement, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    cash_service::cancel_movement(&conn, &current, movement_id, reason)
}
