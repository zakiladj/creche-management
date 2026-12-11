use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::child_subscription::{
    ChildSubscription, ChildSubscriptionOverviewRow, ChildSubscriptionOverviewStatistics, SubscriptionCreationKind,
};
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::cash_service;
use crate::services::child_service;
use crate::services::child_subscription_service::{self, AssignSubscriptionInput, ListChildSubscriptionsOverviewInput};

use super::child_commands::lock_connection;

/// Pure decision: given how many `child_subscriptions` rows the child
/// has *after* the new one was just created, was this their first
/// (`SubscriptionCreated`) or did an earlier one already exist
/// (`SubscriptionRenewed`)? Extracted as its own small, directly
/// -testable function — no database/connection needed — since this
/// service has exactly one function for both "first assignment" and
/// "renewal" (there is no separate `renew_subscription` entry point),
/// so the distinction is resolved here, for audit purposes only,
/// never fed back into business logic.
fn audit_action_for_subscription_count(total_subscriptions_for_child: usize) -> AuditAction {
    if total_subscriptions_for_child > 1 { AuditAction::SubscriptionRenewed } else { AuditAction::SubscriptionCreated }
}

#[tauri::command]
pub(crate) fn assign_subscription_to_child_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: AssignSubscriptionInput,
) -> Result<ChildSubscription, AppError> {
    let mut conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Subscriptions)?;
    let child_id = input.child_id;
    let subscription = child_subscription_service::assign_subscription_to_child(&mut conn, input)?;

    // A payment taken while assigning / renewing is an ordinary ledger
    // row: a CASH one must reach the open cash register exactly like one
    // taken through "Compléter le paiement". The subscription and payment
    // are already committed, so a failure here is logged and never fails
    // the assignment — the row would then show as "non affectée à une caisse".
    if let Err(err) = cash_service::sync_subscription_payments_cash_effect(&conn, &current, subscription.id) {
        eprintln!("[cash] could not link the payment of subscription {} to the cash register: {err}", subscription.id);
    }

    let total_subscriptions = child_subscription_service::list_child_subscriptions(&conn, child_id)?.len();
    let child_name = child_service::get_child(&conn, child_id).ok().map(|child| format!("{} {}", child.first_name, child.last_name));
    let action = audit_action_for_subscription_count(total_subscriptions);
    audit_service::record_event(&conn, &current, action, AuditModule::Subscriptions, Some("CHILD_SUBSCRIPTION"), Some(subscription.id), child_name, None)?;

    Ok(subscription)
}

#[tauri::command]
pub(crate) fn list_child_subscriptions_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<Vec<ChildSubscription>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::list_child_subscriptions(&conn, child_id)
}

#[tauri::command]
pub(crate) fn get_current_child_subscription_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_id: i64,
) -> Result<Option<ChildSubscription>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::get_current_child_subscription(&conn, child_id)
}

/// Fetches one specific `child_subscriptions` row by its own id — the
/// service function (`get_child_subscription_by_id`) already existed
/// (Phase 10.4.2), just never had a command exposing it to the
/// frontend. Needed by the Subscription Monitoring page (Phase 10.6) to
/// load the exact row a "Voir détail"/"Renouveler" action was clicked
/// on, reusing this existing, already-tested lookup rather than
/// duplicating it.
#[tauri::command]
pub(crate) fn get_child_subscription_by_id_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_subscription_id: i64,
) -> Result<ChildSubscription, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::get_child_subscription_by_id(&conn, child_subscription_id)
}

/// Cross-child Subscription Monitoring list (Phase 10.6) — one row per
/// child showing their current subscription, filtered/paginated
/// entirely server-side (rule 44). See
/// `child_subscription_service::list_child_subscriptions_overview`'s
/// own doc comment.
#[tauri::command]
pub(crate) fn list_child_subscriptions_overview_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListChildSubscriptionsOverviewInput,
) -> Result<PagedResult<ChildSubscriptionOverviewRow>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::list_child_subscriptions_overview(&conn, input)
}

/// Classifies one already-existing `child_subscriptions` row as this
/// child's first subscription ever, or a renewal (Phase 16.4) —
/// backend-authoritative, re-derived fresh from `child_subscriptions`
/// on every call, never trusted from or overridable by the frontend.
/// Used by the Subscription Monitoring page's "Voir détail" view so it
/// can show the same fee breakdown the payment receipt PDF shows for
/// the same row.
#[tauri::command]
pub(crate) fn get_subscription_classification_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    child_subscription_id: i64,
) -> Result<SubscriptionCreationKind, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::classify_existing_subscription(&conn, child_subscription_id)
}

/// Global statistics backing the Subscription Monitoring page's cards
/// (Phase 10.6) — see `ChildSubscriptionOverviewStatistics`'s own doc
/// comment on why these ignore the list's own filters.
#[tauri::command]
pub(crate) fn get_child_subscriptions_overview_statistics_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
) -> Result<ChildSubscriptionOverviewStatistics, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    child_subscription_service::get_child_subscriptions_overview_statistics(&conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_subscription_is_a_creation() {
        assert_eq!(audit_action_for_subscription_count(1), AuditAction::SubscriptionCreated);
    }

    #[test]
    fn more_than_one_subscription_is_a_renewal() {
        assert_eq!(audit_action_for_subscription_count(2), AuditAction::SubscriptionRenewed);
        assert_eq!(audit_action_for_subscription_count(3), AuditAction::SubscriptionRenewed);
    }
}
