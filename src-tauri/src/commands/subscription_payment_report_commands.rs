use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::permission::Module;
use crate::models::subscription_payment_report::{PaymentReportRow, PaymentReportSummary, SubscriptionReportRow, SubscriptionReportSummary};
use crate::models::PagedResult;
use crate::services::subscription_payment_report_service::{
    self, PaymentReportFilterInput, PaymentReportListInput, SubscriptionReportFilterInput, SubscriptionReportListInput,
};

use super::child_commands::lock_connection;

/// "Reports Security" rule: `Module::Reports` `VIEW` alone never
/// exposes Subscription data — the Subscription Report also needs
/// `Module::Subscriptions` `VIEW`.
fn require_subscription_report_access(auth: &State<'_, AuthState>, conn: &rusqlite::Connection) -> Result<(), AppError> {
    auth::require_view(auth, conn, Module::Reports)?;
    auth::require_view(auth, conn, Module::Subscriptions)?;
    Ok(())
}

/// Same principle, for the Payment Report: it surfaces cash actually
/// collected (`financial_transactions.entry_date`-bound), which is
/// Finance-sensitive data, not merely subscription data — gated on
/// `Module::Finance` `VIEW`, consistent with how the Financial Report
/// (`financial_report_commands.rs`) and the subscription receipt PDF
/// (`pdf_commands.rs`) are both gated.
fn require_payment_report_access(auth: &State<'_, AuthState>, conn: &rusqlite::Connection) -> Result<(), AppError> {
    auth::require_view(auth, conn, Module::Reports)?;
    auth::require_view(auth, conn, Module::Finance)?;
    Ok(())
}

/// Read-only. Backs the Subscription Report's own top-level stat cards.
#[tauri::command]
pub(crate) fn get_subscription_report_summary_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: SubscriptionReportFilterInput,
) -> Result<SubscriptionReportSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_subscription_report_access(&auth, &conn)?;
    subscription_payment_report_service::get_subscription_report_summary(&conn, input)
}

/// Read-only. Backs the Subscription Report's own paginated detail table.
#[tauri::command]
pub(crate) fn list_subscription_report_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: SubscriptionReportListInput,
) -> Result<PagedResult<SubscriptionReportRow>, AppError> {
    let conn = lock_connection(&state)?;
    require_subscription_report_access(&auth, &conn)?;
    subscription_payment_report_service::list_subscription_report(&conn, input)
}

/// Read-only. Backs the Payment Report's own top-level stat cards.
#[tauri::command]
pub(crate) fn get_payment_report_summary_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: PaymentReportFilterInput,
) -> Result<PaymentReportSummary, AppError> {
    let conn = lock_connection(&state)?;
    require_payment_report_access(&auth, &conn)?;
    subscription_payment_report_service::get_payment_report_summary(&conn, input)
}

/// Read-only. Backs the Payment Report's own paginated detail table.
#[tauri::command]
pub(crate) fn list_payment_report_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: PaymentReportListInput,
) -> Result<PagedResult<PaymentReportRow>, AppError> {
    let conn = lock_connection(&state)?;
    require_payment_report_access(&auth, &conn)?;
    subscription_payment_report_service::list_payment_report(&conn, input)
}
