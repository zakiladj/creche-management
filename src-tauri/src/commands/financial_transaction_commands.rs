use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::financial_category::FinancialCategory;
use crate::models::financial_transaction::{FinancialStatistics, FinancialTransactionRow};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::cash_service;
use crate::services::child_service;
use crate::services::financial_transaction_service::{
    self, ListFinancialTransactionsInput, RegisterSubscriptionPaymentApiInput, SubscriptionPaymentResult,
};

use super::child_commands::lock_connection;

/// Registers a payment against one child subscription — atomically
/// advances that subscription's payment progress and records the
/// accounting transaction it represents (see
/// `financial_transaction_service::register_subscription_payment`'s
/// own doc comment). The one mutating command in this file; every
/// other command here is a plain read. Audited as exactly **one**
/// `PAYMENT_REGISTERED` event — the business operation itself already
/// atomically updates both the subscription's payment progress and
/// the accounting transaction as a single action from the user's own
/// point of view, so it gets a single audit entry, never two
/// confusing ones for what is really one click.
#[tauri::command]
pub(crate) fn register_subscription_payment_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: RegisterSubscriptionPaymentApiInput,
) -> Result<SubscriptionPaymentResult, AppError> {
    let mut conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let result = financial_transaction_service::register_subscription_payment(&mut conn, input)?;

    let child_name = child_service::get_child(&conn, result.child_subscription.child_id).ok().map(|child| format!("{} {}", child.first_name, child.last_name));
    let details = format!("Montant: {:.2}", result.transaction.amount);
    audit_service::record_event(&conn, &current, AuditAction::PaymentRegistered, AuditModule::Finance, Some("CHILD_SUBSCRIPTION"), Some(result.child_subscription.id), child_name, Some(details))?;

    // Phase 19: a payment received in cash also moves the physical cash
    // register (linked, never duplicated). The payment is already
    // committed, so a failure here must not fail it — the row would then
    // simply show up as "non affectée à une caisse".
    if let Err(err) = cash_service::sync_transaction_cash_effect(&conn, &current, result.transaction.id) {
        eprintln!("[cash] could not link payment {} to the cash register: {err}", result.transaction.id);
    }

    Ok(result)
}

#[tauri::command]
pub(crate) fn list_financial_transactions_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListFinancialTransactionsInput,
) -> Result<PagedResult<FinancialTransactionRow>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    financial_transaction_service::list_financial_transactions(&conn, input)
}

#[tauri::command]
pub(crate) fn list_financial_categories_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Vec<FinancialCategory>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    financial_transaction_service::list_financial_categories(&conn)
}

#[tauri::command]
pub(crate) fn get_financial_statistics_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<FinancialStatistics, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    financial_transaction_service::get_financial_statistics(&conn)
}
