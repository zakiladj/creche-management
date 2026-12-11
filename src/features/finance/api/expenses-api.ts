import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  Expense,
  ExpenseBreakdownParams,
  ExpenseCategoryBucket,
  ExpenseInput,
  ExpenseSummary,
  ExpensesListParams,
} from "../types/expense";
import type { FinancialCategory, PagedResult } from "../types/finance";

/**
 * Centralized Tauri bridge for Expense Management (Phase 18). UI
 * components never call `invoke()` directly. Invoice access is
 * expense-scoped: only an `expense_id` (plus, on import, a path the
 * user picked through the native dialog) ever crosses the boundary.
 */

export function listExpenseCategories(): Promise<FinancialCategory[]> {
  return invoke<FinancialCategory[]>("list_expense_categories_command");
}

export function createExpenseCategory(name: string): Promise<FinancialCategory> {
  return invoke<FinancialCategory>("create_expense_category_command", { name });
}

export function updateExpenseCategory(id: number, name: string): Promise<FinancialCategory> {
  return invoke<FinancialCategory>("update_expense_category_command", { id, name });
}

export function setExpenseCategoryActive(id: number, isActive: boolean): Promise<FinancialCategory> {
  return invoke<FinancialCategory>("set_expense_category_active_command", { id, isActive });
}

export function createExpense(input: ExpenseInput): Promise<Expense> {
  return invoke<Expense>("create_expense_command", { input });
}

export function updateExpense(id: number, input: ExpenseInput): Promise<Expense> {
  return invoke<Expense>("update_expense_command", { id, input });
}

export function cancelExpense(id: number): Promise<Expense> {
  return invoke<Expense>("cancel_expense_command", { id });
}

export function listExpenses(params: ExpensesListParams): Promise<PagedResult<Expense>> {
  return invoke<PagedResult<Expense>>("list_expenses_command", { input: params });
}

export function getExpenseSummary(params: ExpensesListParams): Promise<ExpenseSummary> {
  return invoke<ExpenseSummary>("get_expense_summary_command", { input: params });
}

export function getExpenseBreakdown(params: ExpenseBreakdownParams): Promise<ExpenseCategoryBucket[]> {
  return invoke<ExpenseCategoryBucket[]>("get_expense_breakdown_command", { input: params });
}

export function attachExpenseInvoice(expenseId: number, sourcePath: string): Promise<Expense> {
  return invoke<Expense>("attach_expense_invoice_command", { expenseId, sourcePath });
}

export function removeExpenseInvoice(expenseId: number): Promise<Expense> {
  return invoke<Expense>("remove_expense_invoice_command", { expenseId });
}

export function openExpenseInvoice(expenseId: number): Promise<void> {
  return invoke<void>("open_expense_invoice_command", { expenseId });
}

export function saveExpenseInvoiceAs(expenseId: number): Promise<void> {
  return invoke<void>("save_expense_invoice_as_command", { expenseId });
}

/** Native file picker restricted to the accepted invoice formats. `null` on cancel. */
export async function selectInvoiceFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Facture (PDF, JPG, PNG)", extensions: ["pdf", "jpg", "jpeg", "png"] }],
  });
  return typeof selected === "string" ? selected : null;
}
