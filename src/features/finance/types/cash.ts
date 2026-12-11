/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/cash.rs and src-tauri/src/services/cash_service.rs).
 * Cash balance (liquidity) is a different dimension from revenue /
 * expense / profit. Field names are snake_case on purpose.
 */

export type CashSessionStatus = "OPEN" | "CLOSED";
export type CashDirection = "IN" | "OUT";
export type CashMovementStatus = "ACTIVE" | "CANCELLED";

export type CashMovementType =
  | "PAYMENT_CASH_IN"
  | "EXPENSE_CASH_OUT"
  | "MANUAL_CASH_IN"
  | "MANUAL_CASH_OUT"
  | "DEPOSIT"
  | "WITHDRAWAL"
  | "ADJUSTMENT_IN"
  | "ADJUSTMENT_OUT";

/** The movement types a user may create by hand — direction comes from the type. */
export type ManualCashMovementType = Exclude<CashMovementType, "PAYMENT_CASH_IN" | "EXPENSE_CASH_OUT">;

export interface CashSession {
  id: number;
  status: CashSessionStatus;
  /** RFC3339 UTC timestamp. */
  opened_at: string;
  opened_by_name: string;
  opening_amount: number;
  opening_notes: string | null;
  closed_at: string | null;
  closed_by_name: string | null;
  closing_notes: string | null;
  cash_in_total: number;
  cash_out_total: number;
  payments_in_total: number;
  expenses_out_total: number;
  manual_in_total: number;
  manual_out_total: number;
  /** `opening_amount + cash_in_total - cash_out_total` (the stored closing snapshot once closed). */
  theoretical_balance: number;
  counted_amount: number | null;
  /** counted − theoretical: positive = excédent, negative = manque. */
  difference_amount: number | null;
  movement_count: number;
}

export interface CashMovement {
  id: number;
  session_id: number;
  movement_type: CashMovementType;
  direction: CashDirection;
  amount: number;
  reference: string | null;
  description: string | null;
  notes: string | null;
  status: CashMovementStatus;
  occurred_at: string;
  created_by_name: string;
  cancelled_at: string | null;
  cancel_reason: string | null;
}

export interface UnassignedCashTransaction {
  transaction_id: number;
  reference: string;
  direction: CashDirection;
  amount: number;
  entry_date: string;
  description: string | null;
}

export interface UnassignedCashSummary {
  count: number;
  items: UnassignedCashTransaction[];
}

export interface CashSessionsListParams {
  page?: number;
  page_size?: number;
  status?: CashSessionStatus;
  date_from?: string;
  date_to?: string;
  sort_by?: "opened_at" | "closed_at" | "opening_amount" | "difference_amount";
  sort_direction?: "ASC" | "DESC";
}
