/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/attendance_report.rs and
 * src-tauri/src/services/attendance_report_service.rs). Field names
 * are snake_case on purpose — same convention as every other
 * feature's own `types/*.ts`. Reuses the Attendance feature's own
 * `AttendanceStatus`/`AttendanceMethod` and the Subscriptions
 * feature's own `DayType` rather than redefining them a third time —
 * the same precedented cross-feature type import this project already
 * uses elsewhere (e.g. `ChildSubscriptionOverviewRow` importing
 * `SubscriptionType`).
 */

import type { AttendanceMethod, AttendanceStatus } from "@/features/attendance/types/attendance";
import type { DayType } from "@/features/subscriptions/types/subscription";

/**
 * Matches `AttendanceSummary` exactly — the one canonical count/rate
 * shape reused by every report. `attendance_rate` is always
 * backend-computed (`present + late) / total`, as a percentage, `0`
 * when `total` is `0`) — never recomputed on the frontend, so every
 * report shows a consistent percentage.
 */
export interface AttendanceSummary {
  total: number;
  present: number;
  absent: number;
  late: number;
  excused: number;
  attendance_rate: number;
}

/** Matches `AttendanceReportRow` exactly — one existing attendance record enriched for reporting display. */
export interface AttendanceReportRow {
  id: number;
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  registration_number: string;
  child_photo_path: string | null;
  /** The historically-stored class for this specific record — never the child's current class. */
  class_id: number | null;
  class_name: string | null;
  /** ISO-8601 date (YYYY-MM-DD). */
  date: string;
  status: AttendanceStatus;
  method: AttendanceMethod;
  check_in_time: string | null;
  check_out_time: string | null;
  notes: string | null;
  /** `null` when no active subscription covered this specific date. */
  day_type: DayType | null;
}

/** Matches `ClassAttendanceSummary` exactly. */
export interface ClassAttendanceSummary {
  class_id: number;
  class_name: string;
  /** The class's *current* roster size — shown for context only, never the attendance-rate denominator. */
  total_children_in_class: number;
  summary: AttendanceSummary;
}

/** Matches `ChildAttendanceSummary` exactly. */
export interface ChildAttendanceSummary {
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  registration_number: string;
  /** The child's *current* class — distinct from each row's own historical `class_id`. */
  current_class_id: number | null;
  current_class_name: string | null;
  summary: AttendanceSummary;
  /** "HH:MM", local time — `null` if nothing to average. */
  average_check_in_time: string | null;
  average_check_out_time: string | null;
}

/** Matches `ClassAttendanceBreakdownRow` exactly — one slice of the Period Overview's "by class" breakdown. */
export interface ClassAttendanceBreakdownRow {
  class_id: number;
  class_name: string;
  summary: AttendanceSummary;
}

/** Matches `DayTypeAttendanceBreakdownRow` exactly — one slice of the Period Overview's "by day type" breakdown. */
export interface DayTypeAttendanceBreakdownRow {
  day_type: DayType | null;
  summary: AttendanceSummary;
}

/** Matches `PeriodAttendanceOverview` exactly. */
export interface PeriodAttendanceOverview {
  summary: AttendanceSummary;
  by_class: ClassAttendanceBreakdownRow[];
  by_day_type: DayTypeAttendanceBreakdownRow[];
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Matches `AttendanceReportFilterInput` exactly — every field optional. */
export interface AttendanceReportFilterInput {
  class_id?: number;
  child_id?: number;
  date_from?: string;
  date_to?: string;
  status?: AttendanceStatus;
  day_type?: DayType;
}

/** Matches `AttendanceReportListInput` exactly. */
export interface AttendanceReportListInput extends AttendanceReportFilterInput {
  page?: number;
  page_size?: number;
  sort_by?: "date" | "created_at" | "status";
  sort_direction?: "ASC" | "DESC";
}

/** Matches `ClassAttendanceSummaryInput` exactly. */
export interface ClassAttendanceSummaryInput {
  class_id: number;
  date_from?: string;
  date_to?: string;
}

/** Matches `ChildAttendanceSummaryInput` exactly. */
export interface ChildAttendanceSummaryInput {
  child_id: number;
  date_from?: string;
  date_to?: string;
}

/** Matches `PeriodAttendanceOverviewInput` exactly — both dates required. */
export interface PeriodAttendanceOverviewInput {
  date_from: string;
  date_to: string;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface ReportApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}
