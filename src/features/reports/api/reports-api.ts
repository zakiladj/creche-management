import { invoke } from "@tauri-apps/api/core";

import type {
  AttendanceReportFilterInput,
  AttendanceReportListInput,
  AttendanceReportRow,
  AttendanceSummary,
  ChildAttendanceSummary,
  ChildAttendanceSummaryInput,
  ClassAttendanceSummary,
  ClassAttendanceSummaryInput,
  PagedResult,
  PeriodAttendanceOverview,
  PeriodAttendanceOverviewInput,
} from "../types/report";

/**
 * Centralized Tauri bridge for the Reports feature (Phase 12.1). UI
 * components must never call `invoke()` directly — they go through
 * functions here instead, so the IPC contract (command name, argument
 * shape) lives in one place. Mirrors `attendance-api.ts`/`finance-api.ts`.
 * Every function here is read-only — none of them can create, update,
 * or delete an attendance record.
 */
export function getAttendanceSummary(input: AttendanceReportFilterInput): Promise<AttendanceSummary> {
  return invoke<AttendanceSummary>("get_attendance_summary_command", { input });
}

export function listAttendanceReport(input: AttendanceReportListInput): Promise<PagedResult<AttendanceReportRow>> {
  return invoke<PagedResult<AttendanceReportRow>>("list_attendance_report_command", { input });
}

export function getClassAttendanceSummary(input: ClassAttendanceSummaryInput): Promise<ClassAttendanceSummary> {
  return invoke<ClassAttendanceSummary>("get_class_attendance_summary_command", { input });
}

export function getChildAttendanceSummary(input: ChildAttendanceSummaryInput): Promise<ChildAttendanceSummary> {
  return invoke<ChildAttendanceSummary>("get_child_attendance_summary_command", { input });
}

export function getPeriodAttendanceOverview(input: PeriodAttendanceOverviewInput): Promise<PeriodAttendanceOverview> {
  return invoke<PeriodAttendanceOverview>("get_period_attendance_overview_command", { input });
}
