use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::permission::Module;
use crate::models::subscription_plan::SubscriptionPlan;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::subscription_plan_service::{
    self, CreateSubscriptionPlanInput, ListSubscriptionPlansInput, UpdateSubscriptionPlanInput,
};

use super::child_commands::lock_connection;

#[tauri::command]
pub(crate) fn create_subscription_plan_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateSubscriptionPlanInput,
) -> Result<SubscriptionPlan, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Subscriptions)?;
    let plan = subscription_plan_service::create_subscription_plan(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Subscriptions, Some("SUBSCRIPTION_PLAN"), Some(plan.id), Some(plan.title.clone()), None)?;
    Ok(plan)
}

#[tauri::command]
pub(crate) fn get_subscription_plan_by_id_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    subscription_plan_id: i64,
) -> Result<SubscriptionPlan, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    subscription_plan_service::get_subscription_plan_by_id(&conn, subscription_plan_id)
}

#[tauri::command]
pub(crate) fn list_subscription_plans_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListSubscriptionPlansInput,
) -> Result<PagedResult<SubscriptionPlan>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Subscriptions)?;
    subscription_plan_service::list_subscription_plans(&conn, input)
}

#[tauri::command]
pub(crate) fn update_subscription_plan_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateSubscriptionPlanInput,
) -> Result<SubscriptionPlan, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Subscriptions)?;
    let plan = subscription_plan_service::update_subscription_plan(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Subscriptions, Some("SUBSCRIPTION_PLAN"), Some(plan.id), Some(plan.title.clone()), None)?;
    Ok(plan)
}

#[tauri::command]
pub(crate) fn delete_subscription_plan_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Subscriptions)?;
    let label = subscription_plan_service::get_subscription_plan_by_id(&conn, id).ok().map(|plan| plan.title);
    subscription_plan_service::delete_subscription_plan(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Delete, AuditModule::Subscriptions, Some("SUBSCRIPTION_PLAN"), Some(id), label, None)?;
    Ok(())
}
