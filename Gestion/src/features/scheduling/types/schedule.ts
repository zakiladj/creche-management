/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/schedule_entry.rs and
 * src-tauri/src/services/schedule_entry_service.rs). Field names are
 * snake_case on purpose — same convention as every other feature's
 * own `types/*.ts`.
 */

/** Matches `ScheduleEntry` exactly. */
export interface ScheduleEntry {
  id: number;
  class_id: number;
  employee_id: number;
  activity_name: string;
  /** ISO-8601 date (YYYY-MM-DD). */
  schedule_date: string;
  /** Zero-padded 24-hour "HH:MM". */
  start_time: string;
  /** Zero-padded 24-hour "HH:MM". */
  end_time: string;
  note: string | null;
  created_by: string | null;
  updated_by: string | null;
  created_at: string;
  updated_at: string;
}

/**
 * Matches `ScheduleEntryRow` exactly — the enriched read-model the
 * weekly view actually renders. `class_name`/`employee_*` always
 * reflect the class/employee's *current* name (no historical
 * snapshot — a disclosed limitation, see migration 0014's own
 * comment).
 */
export interface ScheduleEntryRow {
  id: number;
  class_id: number;
  class_name: string;
  employee_id: number;
  employee_first_name: string;
  employee_last_name: string;
  activity_name: string;
  schedule_date: string;
  start_time: string;
  end_time: string;
  note: string | null;
}

/** Matches `CreateScheduleEntryInput` exactly. */
export interface CreateScheduleEntryInput {
  class_id: number;
  employee_id: number;
  activity_name: string;
  schedule_date: string;
  start_time: string;
  end_time: string;
  note?: string;
}

/** Matches `UpdateScheduleEntryInput` exactly. */
export interface UpdateScheduleEntryInput {
  class_id: number;
  employee_id: number;
  activity_name: string;
  schedule_date: string;
  start_time: string;
  end_time: string;
  note?: string;
}

/**
 * Matches `ListScheduleEntriesInput` exactly — `date_from`/`date_to`
 * are both mandatory: the weekly view always has a concrete selected
 * week, unlike most other list filters in this project.
 */
export interface ListScheduleEntriesInput {
  date_from: string;
  date_to: string;
  class_id?: number;
  employee_id?: number;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ScheduleApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
