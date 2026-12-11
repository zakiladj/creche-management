/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/expense.rs and
 * src-tauri/src/services/expense_service.rs). A "charge" is a
 * `financial_transactions` row (type EXPENSE) — there is no separate
 * table. Field names are snake_case on purpose.
 */

import type { PaymentMethod } from "./finance";

export type ExpenseStatus = "ACTIVE" | "CANCELLED";

export interface Expense {
  id: number;
  /** Backend-formatted, e.g. "CHG-000042" — display only, never sent back. */
  reference: string;
  category_id: number | null;
  category_name: string | null;
  category_is_active: boolean;
  /** ISO-8601 date (YYYY-MM-DD). */
  expense_date: string;
  amount: number;
  label: string;
  supplier: string | null;
  invoice_number: string | null;
  notes: string | null;
  status: ExpenseStatus;
  /** `null` = not specified (every charge before Phase 19). Only CASH moves the cash register. */
  payment_method: PaymentMethod | null;
  has_attachment: boolean;
  /** Original file name only — the stored path never reaches the frontend. */
  attachment_name: string | null;
  created_by: string | null;
  created_at: string;
  updated_at: string;
}

export interface ExpenseInput {
  category_id: number;
  expense_date: string;
  amount: number;
  label: string;
  supplier: string | null;
  invoice_number: string | null;
  notes: string | null;
  payment_method: PaymentMethod | null;
}

export interface ExpenseSummary {
  total_amount: number;
  active_count: number;
  cancelled_count: number;
}

export interface ExpenseCategoryBucket {
  category_id: number | null;
  category_name: string | null;
  total_amount: number;
  expense_count: number;
}

export interface ExpensesListParams {
  page?: number;
  page_size?: number;
  search?: string;
  category_id?: number;
  status?: ExpenseStatus;
  supplier?: string;
  date_from?: string;
  date_to?: string;
  sort_by?: "expense_date" | "amount" | "label" | "category" | "status" | "created_at";
  sort_direction?: "ASC" | "DESC";
}

export interface ExpenseBreakdownParams {
  date_from?: string;
  date_to?: string;
}
