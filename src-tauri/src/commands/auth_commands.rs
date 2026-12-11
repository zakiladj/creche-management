use tauri::State;

use crate::auth::AuthState;
use crate::database::DbState;
use crate::error::AppError;
use crate::models::user::AuthenticatedUser;
use crate::services::auth_service::{self, CreateFirstAdminInput, LoginInput};

use super::child_commands::lock_connection;

/// Read-only, unauthenticated by design (there cannot be a session yet
/// when this is relevant) — the frontend's own "show First Admin
/// Setup vs. show the Login screen" decision.
#[tauri::command]
pub(crate) fn is_initialized_command(state: State<'_, DbState>) -> Result<bool, AppError> {
    let conn = lock_connection(&state)?;
    auth_service::is_initialized(&conn)
}

#[tauri::command]
pub(crate) fn create_first_admin_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: CreateFirstAdminInput) -> Result<AuthenticatedUser, AppError> {
    let conn = lock_connection(&state)?;
    auth_service::create_first_admin(&conn, &auth, input)
}

#[tauri::command]
pub(crate) fn login_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: LoginInput) -> Result<AuthenticatedUser, AppError> {
    let conn = lock_connection(&state)?;
    auth_service::login(&conn, &auth, input)
}

#[tauri::command]
pub(crate) fn logout_command(auth: State<'_, AuthState>) -> Result<(), AppError> {
    auth_service::logout(&auth);
    Ok(())
}

/// Backs the app's own startup check ("is someone already logged in
/// in this running process") — always safe to call, returns `None`
/// rather than an error when nobody is logged in.
#[tauri::command]
pub(crate) fn get_current_session_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Option<AuthenticatedUser>, AppError> {
    let conn = lock_connection(&state)?;
    auth_service::get_current_session(&conn, &auth)
}
