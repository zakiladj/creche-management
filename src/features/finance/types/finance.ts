/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/{financial_transaction,financial_category}.rs
 * and src-tauri/src/services/financial_transaction_service.rs). Field
 * names are snake_case on purpose — same convention as
 * `types/subscription.ts`.
 */

import type { ChildSubscription } from "@/features/subscriptions/types/subscription";

export type TransactionType = "REVENUE" | "EXPENSE";

/** A closed set with an explicit "other" catch-all — this phase's own spec named these three examples. */
export type TransactionSourceType = "CHILD_SUBSCRIPTION" | "EMPLOYEE_PAYMENT" | "OTHER";

export type PaymentMethod = "CASH" | "BANK_TRANSFER" | "CARD" | "OTHER";

export interface FinancialCategory {
  id: number;
  name: string;
  category_type: TransactionType;
  /** Soft deactivation (Phase 18) — an inactive category still resolves on history but is refused for a new charge. */
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

/** Matches `FinancialTransaction` exactly — the plain table row, returned by `registerSubscriptionPayment`. */
export interface FinancialTransaction {
  id: number;
  transaction_type: TransactionType;
  category_id: number | null;
  amount: number;
  /** ISO-8601 date (YYYY-MM-DD). */
  entry_date: string;
  source_type: TransactionSourceType;
  source_id: number | null;
  payment_method: PaymentMethod | null;
  notes: string | null;
  created_by: string | null;
  updated_by: string | null;
  created_at: string;
  updated_at: string;
}

/**
 * Matches `FinancialTransactionRow` exactly — the Financial
 * Transactions page's own list projection, enriched with the
 * category's name and (only for `source_type = CHILD_SUBSCRIPTION`)
 * the source child's name.
 */
export interface FinancialTransactionRow {
  id: number;
  transaction_type: TransactionType;
  category_id: number | null;
  category_name: string | null;
  amount: number;
  entry_date: string;
  source_type: TransactionSourceType;
  source_id: number | null;
  source_child_first_name: string | null;
  source_child_last_name: string | null;
  payment_method: PaymentMethod | null;
  notes: string | null;
  /** "User who registered payment (if available)" (Phase 10.7.2) — always `null` today, no auth system exists yet. */
  created_by: string | null;
  created_at: string;
}

export interface PeriodFinancialStats {
  revenue: number;
  expenses: number;
  balance: number;
}

/** Matches `FinancialStatistics` — "Weekly" is a rolling 7-day window, "Monthly" the current calendar month (see the Rust model's own doc comment). */
export interface FinancialStatistics {
  today: PeriodFinancialStats;
  this_week: PeriodFinancialStats;
  this_month: PeriodFinancialStats;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same as every other feature's own copy. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/**
 * Matches `ListFinancialTransactionsInput` in financial_transaction_service.rs.
 * `source_type`/`source_id` (Phase 10.7.2) are what
 * `useSubscriptionPaymentHistory` sends to scope this exact same list
 * down to one subscription's own payments — reusing this endpoint
 * wholesale, never a second "get payments for this subscription" command.
 */
export interface FinancialTransactionsListParams {
  page?: number;
  page_size?: number;
  transaction_type?: TransactionType;
  category_id?: number;
  source_type?: TransactionSourceType;
  source_id?: number;
  payment_method?: PaymentMethod;
  date_from?: string;
  date_to?: string;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface FinanceApiError {
  kind: "Validation" | "NotFound" | "Database" | "Unauthenticated" | "Forbidden";
  message: string;
}

/**
 * Matches `RegisterSubscriptionPaymentApiInput` exactly. Deliberately
 * has no `paid_amount`/`remaining_amount`/`payment_status`/`notes`
 * fields — all four are computed server-side, never sent as input.
 */
export interface RegisterSubscriptionPaymentInput {
  child_subscription_id: number;
  amount: number;
  /** ISO-8601 date (YYYY-MM-DD). */
  entry_date: string;
  payment_method?: PaymentMethod;
}

/** Matches `SubscriptionPaymentResult` — both freshly-updated records, so the UI can refresh without a second round trip. */
export interface SubscriptionPaymentResult {
  child_subscription: ChildSubscription;
  transaction: FinancialTransaction;
}
