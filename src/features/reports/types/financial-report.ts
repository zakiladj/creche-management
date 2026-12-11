/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/financial_report.rs and
 * src-tauri/src/services/financial_report_service.rs). Reuses the
 * Finance feature's own `TransactionType`/`TransactionSourceType`/
 * `PaymentMethod` and the Subscriptions feature's own `DayType` rather
 * than redefining them again — the same precedented cross-feature
 * type import Phase 12.2's own types file already used.
 */

import type { PaymentMethod, TransactionSourceType, TransactionType } from "@/features/finance/types/finance";
import type { DayType } from "@/features/subscriptions/types/subscription";

/** Matches `FinancialReportSummary` exactly. */
export interface FinancialReportSummary {
  total_revenue: number;
  total_expenses: number;
  net_balance: number;
  revenue_transaction_count: number;
  expense_transaction_count: number;
  total_transaction_count: number;
  average_revenue_transaction: number;
  average_expense_transaction: number;
}

/** Matches `FinancialReportRow` exactly — `child_*`/`class_*`/plan/day_type are null for a non-subscription transaction. */
export interface FinancialReportRow {
  transaction_id: number;
  /** ISO-8601 date (YYYY-MM-DD) — the only date this report filters/sorts on. */
  entry_date: string;
  transaction_type: TransactionType;
  category_id: number | null;
  category_name: string | null;
  amount: number;
  payment_method: PaymentMethod | null;
  source_type: TransactionSourceType;
  child_id: number | null;
  child_first_name: string | null;
  child_last_name: string | null;
  /** The child's *current* class — `child_subscriptions` has no historical class column. */
  class_id: number | null;
  class_name: string | null;
  subscription_plan_id: number | null;
  plan_title: string | null;
  day_type: DayType | null;
  notes: string | null;
}

export type TrendGranularity = "DAILY" | "WEEKLY" | "MONTHLY";

/** Matches `FinancialTrendPoint` exactly. */
export interface FinancialTrendPoint {
  /** ISO date (Daily/Weekly) or "YYYY-MM" (Monthly), depending on `granularity`. */
  period_label: string;
  revenue: number;
  expenses: number;
}

/** Matches `FinancialTrendResult` exactly. */
export interface FinancialTrendResult {
  granularity: TrendGranularity;
  points: FinancialTrendPoint[];
}

/** Matches `PaymentMethodRevenueBucket` exactly. */
export interface PaymentMethodRevenueBucket {
  payment_method: PaymentMethod | null;
  revenue: number;
  transaction_count: number;
}

/** Matches `ClassRevenueBucket` exactly — `class_id: null` covers both "no linked child" and "child has no class." */
export interface ClassRevenueBucket {
  class_id: number | null;
  class_name: string | null;
  revenue: number;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same as Phase 12.2's own types file. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Matches `FinancialReportFilterInput` exactly — every field optional. */
export interface FinancialReportFilterInput {
  transaction_type?: TransactionType;
  category_id?: number;
  payment_method?: PaymentMethod;
  class_id?: number;
  subscription_plan_id?: number;
  day_type?: DayType;
  child_id?: number;
  date_from?: string;
  date_to?: string;
}

/** Matches `FinancialReportListInput` exactly. */
export interface FinancialReportListInput extends FinancialReportFilterInput {
  page?: number;
  page_size?: number;
  sort_by?: "entry_date" | "amount" | "type" | "created_at";
  sort_direction?: "ASC" | "DESC";
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ReportApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
