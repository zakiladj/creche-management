/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/subscription_payment_report.rs and
 * src-tauri/src/services/subscription_payment_report_service.rs).
 * Reuses the Subscriptions feature's own `ChildSubscriptionStatus`/
 * `PaymentStatus`/`DayType` and the Finance feature's own
 * `PaymentMethod` rather than redefining them a third/fourth time —
 * the same precedented cross-feature type import this project already
 * uses (e.g. `attendance/types/attendance.ts` importing `DayType`).
 */

import type { PaymentMethod } from "@/features/finance/types/finance";
import type { ChildSubscriptionStatus, DayType, PaymentStatus } from "@/features/subscriptions/types/subscription";

/** Matches `SubscriptionReportSummary` exactly. */
export interface SubscriptionReportSummary {
  total_subscriptions: number;
  active: number;
  expired: number;
  upcoming: number;
  cancelled: number;
  half_day: number;
  full_day: number;
  distinct_children: number;
  total_expected_amount: number;
  total_paid_amount: number;
  total_remaining_amount: number;
  paid_count: number;
  partial_count: number;
  unpaid_count: number;
}

/** Matches `SubscriptionReportRow` exactly. */
export interface SubscriptionReportRow {
  child_subscription_id: number;
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  registration_number: string;
  /** The child's *current* class — `child_subscriptions` has no historical class column. */
  class_id: number | null;
  class_name: string | null;
  subscription_plan_id: number;
  plan_title: string;
  day_type: DayType;
  /** ISO-8601 date (YYYY-MM-DD). */
  start_date: string;
  /** ISO-8601 date (YYYY-MM-DD). */
  end_date: string;
  subscription_status: ChildSubscriptionStatus;
  expected_amount: number | null;
  paid_amount: number | null;
  remaining_amount: number | null;
  payment_status: PaymentStatus | null;
}

/**
 * Matches `PaymentReportSummary` exactly — two deliberately different
 * halves. `total_expected_amount`/`total_remaining_amount`/
 * `paid_count`/`partial_count`/`unpaid_count` are a *current-state*
 * subscription snapshot (never date-bound). `transaction_count`/
 * `total_collected` are the *period-bound* cash-flow figures (via
 * `financial_transactions.entry_date`).
 */
export interface PaymentReportSummary {
  total_expected_amount: number;
  total_remaining_amount: number;
  paid_count: number;
  partial_count: number;
  unpaid_count: number;
  transaction_count: number;
  total_collected: number;
}

/** Matches `PaymentReportRow` exactly — one existing `financial_transactions` row. */
export interface PaymentReportRow {
  transaction_id: number;
  /** ISO-8601 date (YYYY-MM-DD) — the actual date filtered on for this report. */
  entry_date: string;
  /** This transaction's own amount — never the subscription's cumulative paid total. */
  transaction_amount: number;
  payment_method: PaymentMethod | null;
  notes: string | null;
  child_subscription_id: number;
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  registration_number: string;
  class_id: number | null;
  class_name: string | null;
  subscription_plan_id: number;
  plan_title: string;
  day_type: DayType;
  /** The linked subscription's *current* expected/remaining/status — shown for context. */
  expected_amount: number | null;
  remaining_amount: number | null;
  payment_status: PaymentStatus | null;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Matches `SubscriptionReportFilterInput` exactly — every field optional. */
export interface SubscriptionReportFilterInput {
  class_id?: number;
  subscription_plan_id?: number;
  day_type?: DayType;
  payment_status?: PaymentStatus;
  subscription_status?: ChildSubscriptionStatus;
  child_id?: number;
  date_from?: string;
  date_to?: string;
}

/** Matches `SubscriptionReportListInput` exactly. */
export interface SubscriptionReportListInput extends SubscriptionReportFilterInput {
  page?: number;
  page_size?: number;
  sort_by?: "start_date" | "end_date" | "created_at";
  sort_direction?: "ASC" | "DESC";
}

/** Matches `PaymentReportFilterInput` exactly. */
export interface PaymentReportFilterInput {
  class_id?: number;
  subscription_plan_id?: number;
  day_type?: DayType;
  payment_status?: PaymentStatus;
  payment_method?: PaymentMethod;
  child_id?: number;
  date_from?: string;
  date_to?: string;
}

/** Matches `PaymentReportListInput` exactly. */
export interface PaymentReportListInput extends PaymentReportFilterInput {
  page?: number;
  page_size?: number;
  sort_by?: "entry_date" | "amount" | "created_at";
  sort_direction?: "ASC" | "DESC";
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ReportApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
