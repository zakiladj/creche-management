use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::financial_report::{ClassRevenueBucket, FinancialReportRow, FinancialReportSummary, FinancialTrendResult, PaymentMethodRevenueBucket};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::financial_report_service::{self, FinancialReportFilterInput, FinancialReportListInput};

use super::child_commands::lock_connection;

/// "Reports Security" rule: `Module::Reports` `VIEW` alone never
/// exposes Finance data — every command in this file also requires
/// `Module::Finance` `VIEW`.
fn require_financial_report_access(auth: &State<'_, AuthState>, conn: &rusqlite::Connection) -> Result<(), AppError> {
    auth::require_view(auth, conn, Module::Reports)?;
    auth::require_view(auth, conn, Module::Finance)?;
    Ok(())
}

/// Read-only. Backs the Finances report's own top-level stat cards
/// (Recettes/Dépenses/Solde/Transactions).
#[tauri::command]
pub(crate) fn get_financial_report_summary_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: FinancialReportFilterInput) -> Result<FinancialReportSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_financial_report_access(&auth, &conn)?;
    financial_report_service::get_financial_report_summary(&conn, input)
}

/// Read-only. Backs the Finances report's own paginated detail table.
#[tauri::command]
pub(crate) fn list_financial_report_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: FinancialReportListInput) -> Result<PagedResult<FinancialReportRow>, AppError> {
    let conn = lock_connection(&state)?;
    require_financial_report_access(&auth, &conn)?;
    financial_report_service::list_financial_report(&conn, input)
}

/// Read-only. Backs the "Évolution financière" trend chart —
/// `date_from`/`date_to` are required (see `financial_report_service::require_date_range`).
#[tauri::command]
pub(crate) fn get_financial_trend_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: FinancialReportFilterInput) -> Result<FinancialTrendResult, AppError> {
    let conn = lock_connection(&state)?;
    require_financial_report_access(&auth, &conn)?;
    financial_report_service::get_financial_trend(&conn, input)
}

/// Read-only. Backs the "Répartition des recettes" chart's
/// payment-method view.
#[tauri::command]
pub(crate) fn get_revenue_by_payment_method_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: FinancialReportFilterInput,
) -> Result<Vec<PaymentMethodRevenueBucket>, AppError> {
    let conn = lock_connection(&state)?;
    require_financial_report_access(&auth, &conn)?;
    financial_report_service::get_revenue_by_payment_method(&conn, input)
}

/// Read-only. Backs the optional "Recettes par classe" chart.
#[tauri::command]
pub(crate) fn get_revenue_by_class_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: FinancialReportFilterInput) -> Result<Vec<ClassRevenueBucket>, AppError> {
    let conn = lock_connection(&state)?;
    require_financial_report_access(&auth, &conn)?;
    financial_report_service::get_revenue_by_class(&conn, input)
}
