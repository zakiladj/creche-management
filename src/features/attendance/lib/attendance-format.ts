import type { AttendanceMethod, AttendanceStatus, BarcodeScanOutcome } from "../types/attendance";

/** Visible enum labels are French; internal enum values stay English (rule 45/52). */
export const STATUS_LABELS: Record<AttendanceStatus, string> = {
  PRESENT: "Présent",
  ABSENT: "Absent",
  LATE: "Retard",
  EXCUSED: "Excusé",
};

export const METHOD_LABELS: Record<AttendanceMethod, string> = {
  MANUAL: "Manuel",
  BARCODE: "Scanner",
};

/**
 * The exact French confirmation text for each of the four barcode
 * check-in/check-out states (Phase 11.1), so `BarcodeScannerMode`
 * never has to re-derive which message to show from a before/after
 * diff of `check_in_time`/`check_out_time`.
 */
export const BARCODE_OUTCOME_LABELS: Record<BarcodeScanOutcome, string> = {
  CHECKED_IN: "Présence enregistrée",
  ALREADY_CHECKED_IN: "Présence déjà enregistrée",
  CHECKED_OUT: "Sortie enregistrée",
  ALREADY_CHECKED_OUT: "Sortie déjà enregistrée",
};

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from every other feature's own `formatDateFr` (each
 * feature's own file is off-limits to import across features) — same
 * deliberate tradeoff already made repeatedly in this project.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** Builds today's date as a local ISO string (`YYYY-MM-DD`) — never `toISOString()`, which reads UTC and can shift the date near midnight (same reasoning as every other feature's own `todayIsoDate`). */
export function todayIsoDate(): string {
  const now = new Date();
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/** Extracts "HH:MM" from an RFC3339 UTC `check_in_time`, read in the viewer's local time — `null`/malformed input renders as "—". */
export function formatTimeFr(rfc3339: string | null): string {
  if (!rfc3339) return "—";
  const parsed = new Date(rfc3339);
  if (Number.isNaN(parsed.getTime())) return "—";
  return parsed.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
}
