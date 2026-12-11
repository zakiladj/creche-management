//! Tauri commands for Expense Management (Phase 18). Thin: lock the
//! connection, authorize through the existing `FINANCE` permission
//! (`VIEW` to read, `MANAGE` to mutate — no new permission module),
//! delegate to `expense_service`/`expense_attachment_service`, audit
//! successful mutations from the backend-resolved actor. Invoice access
//! is expense-scoped: the frontend only supplies an `expense_id` (plus,
//! on import, a native-dialog-picked source path), never a stored path.
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::expense::{Expense, ExpenseCategoryBucket, ExpenseSummary};
use crate::models::financial_category::FinancialCategory;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::cash_service;
use crate::services::expense_attachment_service;
use crate::services::expense_service::{self, ExpenseBreakdownInput, ExpenseInput, ListExpensesInput};

use super::child_commands::{lock_connection, resolve_app_local_data_dir};

const AUDIT_ENTITY: &str = "EXPENSE";
const AUDIT_CATEGORY_ENTITY: &str = "EXPENSE_CATEGORY";

/// Phase 19: keeps the cash register in step with a charge (linked on
/// create, kept current on edit, cancelled with the charge while its
/// session is still open). The charge is already saved, so a failure here
/// is logged and never fails the command — the charge would then be
/// reported as "non affectée à une caisse".
fn link_cash_effect(conn: &rusqlite::Connection, current: &crate::auth::CurrentUser, expense_id: i64) {
    if let Err(err) = cash_service::sync_transaction_cash_effect(conn, current, expense_id) {
        eprintln!("[cash] could not sync charge {expense_id} with the cash register: {err}");
    }
}

fn expense_label(expense: &Expense) -> String {
    format!("{} — {}", expense.reference, expense.label)
}

fn expense_details(expense: &Expense) -> String {
    format!(
        "Catégorie: {} · Montant: {} DA",
        expense.category_name.as_deref().unwrap_or("Sans catégorie"),
        expense.amount
    )
}

// --- Categories ---

#[tauri::command]
pub(crate) fn list_expense_categories_command(state: State<'_, DbState>, auth: State<'_, AuthState>) -> Result<Vec<FinancialCategory>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    expense_service::list_expense_categories(&conn)
}

#[tauri::command]
pub(crate) fn create_expense_category_command(state: State<'_, DbState>, auth: State<'_, AuthState>, name: String) -> Result<FinancialCategory, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let category = expense_service::create_expense_category(&conn, &name)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Finance, Some(AUDIT_CATEGORY_ENTITY), Some(category.id), Some(category.name.clone()), None)?;
    Ok(category)
}

#[tauri::command]
pub(crate) fn update_expense_category_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64, name: String) -> Result<FinancialCategory, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let category = expense_service::update_expense_category(&conn, id, &name)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some(AUDIT_CATEGORY_ENTITY), Some(category.id), Some(category.name.clone()), None)?;
    Ok(category)
}

#[tauri::command]
pub(crate) fn set_expense_category_active_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64, is_active: bool) -> Result<FinancialCategory, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let category = expense_service::set_expense_category_active(&conn, id, is_active)?;
    let action = if is_active { AuditAction::Activate } else { AuditAction::Deactivate };
    audit_service::record_event(&conn, &current, action, AuditModule::Finance, Some(AUDIT_CATEGORY_ENTITY), Some(category.id), Some(category.name.clone()), None)?;
    Ok(category)
}

// --- Charges ---

#[tauri::command]
pub(crate) fn create_expense_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ExpenseInput) -> Result<Expense, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let expense = expense_service::create_expense(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Finance, Some(AUDIT_ENTITY), Some(expense.id), Some(expense_label(&expense)), Some(expense_details(&expense)))?;
    link_cash_effect(&conn, &current, expense.id);
    Ok(expense)
}

#[tauri::command]
pub(crate) fn update_expense_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64, input: ExpenseInput) -> Result<Expense, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let expense = expense_service::update_expense(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some(AUDIT_ENTITY), Some(expense.id), Some(expense_label(&expense)), Some(expense_details(&expense)))?;
    link_cash_effect(&conn, &current, expense.id);
    Ok(expense)
}

#[tauri::command]
pub(crate) fn get_expense_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Expense, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    expense_service::get_expense(&conn, id)
}

#[tauri::command]
pub(crate) fn list_expenses_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListExpensesInput) -> Result<PagedResult<Expense>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    expense_service::list_expenses(&conn, input)
}

#[tauri::command]
pub(crate) fn get_expense_summary_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ListExpensesInput) -> Result<ExpenseSummary, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    expense_service::get_expense_summary(&conn, input)
}

/// Cancels (never deletes) a charge. Retained, visible, excluded from
/// every total.
#[tauri::command]
pub(crate) fn cancel_expense_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<Expense, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let expense = expense_service::cancel_expense(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some(AUDIT_ENTITY), Some(expense.id), Some(expense_label(&expense)), Some(format!("Charge annulée · {}", expense_details(&expense))))?;
    link_cash_effect(&conn, &current, expense.id);
    Ok(expense)
}

// --- Reports ---

/// "Charges par catégorie" for the Finances report — same access rule
/// as every financial report command: `REPORTS` and `FINANCE` `VIEW`.
#[tauri::command]
pub(crate) fn get_expense_breakdown_command(state: State<'_, DbState>, auth: State<'_, AuthState>, input: ExpenseBreakdownInput) -> Result<Vec<ExpenseCategoryBucket>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Reports)?;
    auth::require_view(&auth, &conn, Module::Finance)?;
    expense_service::get_expense_breakdown(&conn, input)
}

// --- Invoice attachments ---

/// Attaches or replaces an invoice. `source_path` comes from the native
/// file dialog; the destination is derived from `expense_id` alone.
#[tauri::command]
pub(crate) fn attach_expense_invoice_command(
    app: AppHandle,
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    expense_id: i64,
    source_path: String,
) -> Result<Expense, AppError> {
    let data_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let had_invoice = expense_service::get_expense(&conn, expense_id)?.has_attachment;
    let expense = expense_attachment_service::attach_invoice(&conn, &data_root, expense_id, &source_path)?;
    let details = format!("{} : {}", if had_invoice { "Facture remplacée" } else { "Facture jointe" }, expense.attachment_name.as_deref().unwrap_or(""));
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some(AUDIT_ENTITY), Some(expense.id), Some(expense_label(&expense)), Some(details))?;
    Ok(expense)
}

#[tauri::command]
pub(crate) fn remove_expense_invoice_command(app: AppHandle, state: State<'_, DbState>, auth: State<'_, AuthState>, expense_id: i64) -> Result<Expense, AppError> {
    let data_root = resolve_app_local_data_dir(&app)?;
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Finance)?;
    let expense = expense_attachment_service::remove_invoice(&conn, &data_root, expense_id)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Finance, Some(AUDIT_ENTITY), Some(expense.id), Some(expense_label(&expense)), Some("Facture supprimée".to_string()))?;
    Ok(expense)
}

/// Opens the invoice in the OS default viewer. Viewing is not audited.
#[tauri::command]
pub(crate) fn open_expense_invoice_command(app: AppHandle, state: State<'_, DbState>, auth: State<'_, AuthState>, expense_id: i64) -> Result<(), AppError> {
    let data_root = resolve_app_local_data_dir(&app)?;
    let (absolute_path, _name) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Finance)?;
        expense_attachment_service::resolve_invoice_path(&conn, &data_root, expense_id)?
    };
    app.opener().open_path(absolute_path.to_string_lossy().into_owned(), None::<&str>).map_err(|err| {
        eprintln!("[expense] failed to open invoice for expense {expense_id}: {err}");
        AppError::Database("could not open the invoice".to_string())
    })
}

/// Saves a copy of the invoice where the user chooses (native Save
/// dialog; cancelling is not an error). The frontend supplies only the id.
#[tauri::command]
pub(crate) fn save_expense_invoice_as_command(app: AppHandle, state: State<'_, DbState>, auth: State<'_, AuthState>, expense_id: i64) -> Result<(), AppError> {
    let data_root = resolve_app_local_data_dir(&app)?;
    let (absolute_path, name) = {
        let conn = lock_connection(&state)?;
        auth::require_view(&auth, &conn, Module::Finance)?;
        expense_attachment_service::resolve_invoice_path(&conn, &data_root, expense_id)?
    };
    let Some(destination) = app.dialog().file().set_file_name(&name).blocking_save_file() else {
        return Ok(());
    };
    let destination_path = destination.into_path().map_err(|err| {
        eprintln!("[expense] failed to resolve the chosen save destination: {err}");
        AppError::Database("could not save the invoice".to_string())
    })?;
    std::fs::copy(&absolute_path, &destination_path).map_err(|err| {
        eprintln!("[expense] failed to copy invoice to {}: {err}", destination_path.display());
        AppError::Database("could not save the invoice".to_string())
    })?;
    Ok(())
}
