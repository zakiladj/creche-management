use tauri::State;

use crate::auth::{self, AuthState};
use crate::database::DbState;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditModule};
use crate::models::employee::Employee;
use crate::models::permission::Module;
use crate::models::PagedResult;
use crate::services::audit_service;
use crate::services::employee_service::{self, CreateEmployeeInput, ListEmployeesInput, UpdateEmployeeInput};

use super::child_commands::lock_connection;

fn employee_label(employee: &Employee) -> String {
    format!("{} {}", employee.first_name, employee.last_name)
}

#[tauri::command]
pub(crate) fn create_employee_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: CreateEmployeeInput,
) -> Result<Employee, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Employees)?;
    let employee = employee_service::create_employee(&conn, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Create, AuditModule::Employees, Some("EMPLOYEE"), Some(employee.id), Some(employee_label(&employee)), None)?;
    Ok(employee)
}

#[tauri::command]
pub(crate) fn get_employee_by_id_command(state: State<'_, DbState>, auth: State<'_, AuthState>, employee_id: i64) -> Result<Employee, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Employees)?;
    employee_service::get_employee_by_id(&conn, employee_id)
}

#[tauri::command]
pub(crate) fn list_employees_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    input: ListEmployeesInput,
) -> Result<PagedResult<Employee>, AppError> {
    let conn = lock_connection(&state)?;
    auth::require_view(&auth, &conn, Module::Employees)?;
    employee_service::list_employees(&conn, input)
}

#[tauri::command]
pub(crate) fn update_employee_command(
    state: State<'_, DbState>,
    auth: State<'_, AuthState>,
    id: i64,
    input: UpdateEmployeeInput,
) -> Result<Employee, AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Employees)?;
    let employee = employee_service::update_employee(&conn, id, input)?;
    audit_service::record_event(&conn, &current, AuditAction::Update, AuditModule::Employees, Some("EMPLOYEE"), Some(employee.id), Some(employee_label(&employee)), None)?;
    Ok(employee)
}

#[tauri::command]
pub(crate) fn delete_employee_command(state: State<'_, DbState>, auth: State<'_, AuthState>, id: i64) -> Result<(), AppError> {
    let conn = lock_connection(&state)?;
    let current = auth::require_manage(&auth, &conn, Module::Employees)?;
    let label = employee_service::get_employee_by_id(&conn, id).ok().map(|employee| employee_label(&employee));
    employee_service::delete_employee(&conn, id)?;
    audit_service::record_event(&conn, &current, AuditAction::Delete, AuditModule::Employees, Some("EMPLOYEE"), Some(id), label, None)?;
    Ok(())
}
