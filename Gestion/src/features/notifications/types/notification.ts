/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/notification.rs and
 * src-tauri/src/services/notification_service.rs). Field names are
 * snake_case on purpose — same convention as every other feature's
 * own `types/*.ts`.
 */

export type NotificationType = "SUBSCRIPTION" | "PAYMENT" | "ATTENDANCE" | "PLANNING" | "SYSTEM";

export type NotificationSeverity = "INFO" | "WARNING" | "CRITICAL";

/** What `entity_id` refers to, when present — a closed, deliberately narrow set (see migration 0015's own doc comment). */
export type NotificationEntityType = "CHILD";

/** Matches `Notification` exactly. */
export interface Notification {
  id: number;
  notification_type: NotificationType;
  severity: NotificationSeverity;
  title: string;
  message: string;
  entity_type: NotificationEntityType | null;
  entity_id: number | null;
  unique_key: string;
  is_read: boolean;
  created_at: string;
  read_at: string | null;
  dismissed_at: string | null;
}

/** Matches `ListNotificationsInput` exactly — every field optional. */
export interface ListNotificationsInput {
  is_read?: boolean;
  severity?: NotificationSeverity;
  notification_type?: NotificationType;
  include_dismissed?: boolean;
  page?: number;
  page_size?: number;
}

/** Matches `RefreshNotificationsResult` exactly. */
export interface RefreshNotificationsResult {
  created: number;
  resolved: number;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same convention every other feature's own types file already uses. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface NotificationApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
