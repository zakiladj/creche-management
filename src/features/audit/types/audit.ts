/** Matches `models::audit::AuditAction` (src-tauri) exactly — business enum values stay English internally (rule 45). */
export type AuditAction =
  | "CREATE"
  | "UPDATE"
  | "DELETE"
  | "ACTIVATE"
  | "DEACTIVATE"
  | "PAYMENT_REGISTERED"
  | "SUBSCRIPTION_CREATED"
  | "SUBSCRIPTION_RENEWED"
  | "SUBSCRIPTION_UPDATED"
  | "ATTENDANCE_CREATED"
  | "ATTENDANCE_UPDATED"
  | "ATTENDANCE_CHECK_IN"
  | "ATTENDANCE_CHECK_OUT"
  | "PLANNING_CREATED"
  | "PLANNING_UPDATED"
  | "PLANNING_DELETED"
  | "USER_CREATED"
  | "USER_UPDATED"
  | "USER_ACTIVATED"
  | "USER_DEACTIVATED"
  | "PERMISSIONS_UPDATED"
  | "PASSWORD_RESET"
  | "SETTINGS_UPDATED";

/**
 * Matches `models::audit::AuditModule` — deliberately a *different*,
 * smaller set than `auth`'s own `Module` permission matrix (no
 * `REPORTS`/`NOTIFICATIONS`: neither has a mutating action this
 * feature audits).
 */
export type AuditModule = "CHILDREN" | "PARENTS" | "EMPLOYEES" | "CLASSES" | "SUBSCRIPTIONS" | "ATTENDANCE" | "FINANCE" | "PLANNING" | "USERS" | "SETTINGS";

export interface AuditLog {
  id: number;
  user_id: number;
  username_snapshot: string;
  full_name_snapshot: string;
  action: AuditAction;
  module: AuditModule;
  entity_type: string | null;
  entity_id: number | null;
  entity_label: string | null;
  details: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
}

export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface ListAuditLogsInput {
  user_id?: number;
  module?: AuditModule;
  action?: AuditAction;
  /** ISO `YYYY-MM-DD`, inclusive on both ends. */
  date_from?: string;
  date_to?: string;
  search?: string;
  page?: number;
  page_size?: number;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface AuditApiError {
  kind: "Validation" | "NotFound" | "Database" | "Unauthenticated" | "Forbidden";
  message: string;
}
