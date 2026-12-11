/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/attendance.rs and
 * src-tauri/src/services/attendance_service.rs). Field names are
 * snake_case on purpose — same convention as every other feature's own
 * `types/*.ts`.
 */

export type AttendanceStatus = "PRESENT" | "ABSENT" | "LATE" | "EXCUSED";

export type AttendanceMethod = "MANUAL" | "BARCODE";

/** Matches `AttendanceRecord` exactly — the plain table row. */
export interface AttendanceRecord {
  id: number;
  child_id: number;
  class_id: number | null;
  /** ISO-8601 date (YYYY-MM-DD). */
  date: string;
  status: AttendanceStatus;
  method: AttendanceMethod;
  /** RFC3339 UTC timestamp, `null` for ABSENT/EXCUSED. */
  check_in_time: string | null;
  notes: string | null;
  created_by: string | null;
  updated_by: string | null;
  created_at: string;
  updated_at: string;
}

/**
 * Matches `ChildAttendanceRow` exactly — one *existing* attendance
 * record enriched with its child's/class's display names. Backs
 * `listAttendance` and every command's own return value
 * (`createAttendance`/`updateAttendance`/`scanChildBarcode`).
 */
export interface ChildAttendanceRow {
  id: number;
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  registration_number: string;
  child_photo_path: string | null;
  class_id: number | null;
  class_name: string | null;
  /** ISO-8601 date (YYYY-MM-DD). */
  date: string;
  status: AttendanceStatus;
  method: AttendanceMethod;
  check_in_time: string | null;
  /** RFC3339 UTC timestamp (Phase 11.1) — `null` until a barcode checkout scan sets it. */
  check_out_time: string | null;
  notes: string | null;
  created_at: string;
}

/**
 * Matches `BarcodeScanOutcome` exactly (Phase 11.1) — which of the
 * four check-in/check-out states a barcode scan actually produced, so
 * the Scanner UI can show the exact right French confirmation without
 * having to infer it from a before/after diff of
 * `check_in_time`/`check_out_time`.
 */
export type BarcodeScanOutcome = "CHECKED_IN" | "ALREADY_CHECKED_IN" | "CHECKED_OUT" | "ALREADY_CHECKED_OUT";

/** Matches `BarcodeScanResult` exactly — the resulting row plus which outcome occurred. */
export interface BarcodeScanResult {
  row: ChildAttendanceRow;
  outcome: BarcodeScanOutcome;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Matches `CreateAttendanceInput` exactly. No `check_in_time` field — always server-computed from `status`. */
export interface CreateAttendanceInput {
  child_id: number;
  class_id?: number;
  date: string;
  status: AttendanceStatus;
  notes?: string;
}

/** Matches `UpdateAttendanceInput` exactly — an admin correction to an already-recorded day. */
export interface UpdateAttendanceInput {
  status: AttendanceStatus;
  check_in_time?: string;
  notes?: string;
}

/** Matches `ListAttendanceInput` exactly. */
export interface AttendanceListParams {
  page?: number;
  page_size?: number;
  class_id?: number;
  date_from?: string;
  date_to?: string;
  status?: AttendanceStatus;
  method?: AttendanceMethod;
  sort_by?: "date" | "created_at" | "status";
  sort_direction?: "ASC" | "DESC";
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface AttendanceApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
