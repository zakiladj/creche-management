use tauri::State;

use crate::auth::AuthState;
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::AuditLog;
use crate::models::PagedResult;
use crate::services::audit_service::{self, ListAuditLogsInput};

use super::child_commands::lock_connection;

/// Read-only, Admin-only (`audit_service::list_audit_logs` calls
/// `auth::require_admin` as its own first step — there is no
/// `AUDIT_LOG` entry in the customizable Assistant permission matrix
/// at all, by design). Backs the "Historique des activités" page's
/// own filters/pagination — deliberately the only command this
/// feature exposes: no `get_audit_log_by_id`/`update`/`delete`
/// command exists, matching the append-only, list-only UI need.
#[tauri::command]
pub(crate) fn list_audit_logs_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListAuditLogsInput) -> Result<PagedResult<AuditLog>, AppError> {
    let conn = lock_connection(&state)?;
    audit_service::list_audit_logs(&conn, &auth, input)
}
