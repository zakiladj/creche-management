import { invoke } from "@tauri-apps/api/core";

import type {
  AttendanceListParams,
  AttendanceRecord,
  BarcodeScanResult,
  ChildAttendanceRow,
  CreateAttendanceInput,
  PagedResult,
  UpdateAttendanceInput,
} from "../types/attendance";

/**
 * Centralized Tauri bridge for the Attendance feature (Phase 11). UI
 * components must never call `invoke()` directly — they go through
 * functions here instead, so the IPC contract (command name, argument
 * shape) lives in one place. Mirrors `finance-api.ts` exactly.
 */
export function createAttendance(input: CreateAttendanceInput): Promise<ChildAttendanceRow> {
  return invoke<ChildAttendanceRow>("create_attendance_command", { input });
}

export function updateAttendance(id: number, input: UpdateAttendanceInput): Promise<ChildAttendanceRow> {
  return invoke<ChildAttendanceRow>("update_attendance_command", { id, input });
}

export function listAttendance(params: AttendanceListParams): Promise<PagedResult<ChildAttendanceRow>> {
  return invoke<PagedResult<ChildAttendanceRow>>("list_attendance_command", { input: params });
}

export function getChildAttendanceHistory(childId: number): Promise<AttendanceRecord[]> {
  return invoke<AttendanceRecord[]>("get_child_attendance_history_command", { childId });
}

/**
 * Resolves a scanned `registration_number` to a child and runs the
 * full check-in/check-out state machine for today (Phase 11.1) — see
 * `attendance_service::scan_child_barcode`'s own doc comment. Never
 * rejects on a repeat scan; the returned `outcome` says exactly which
 * of the four states occurred.
 */
export function scanChildBarcode(registrationNumber: string): Promise<BarcodeScanResult> {
  return invoke<BarcodeScanResult>("scan_child_barcode_command", { registrationNumber });
}
