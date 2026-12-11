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
  return toIsoDate(now);
}

function toIsoDate(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/** The Monday of the current local week, as an ISO date — used by the Period Overview's "Cette semaine" preset. */
export function startOfWeekIso(): string {
  const now = new Date();
  const dayOfWeek = now.getDay(); // 0 = Sunday
  const daysSinceMonday = dayOfWeek === 0 ? 6 : dayOfWeek - 1;
  const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - daysSinceMonday);
  return toIsoDate(monday);
}

/** The 1st of the current local month, as an ISO date — used by the Period Overview's "Ce mois" preset. */
export function startOfMonthIso(): string {
  const now = new Date();
  return toIsoDate(new Date(now.getFullYear(), now.getMonth(), 1));
}

/**
 * Formats a backend-computed `attendance_rate` (already a `[0, 100]`
 * percentage) for display — the one place this project formats it,
 * never recomputed from raw counts on the frontend (rule: one
 * canonical attendance-rate definition, computed once, backend-side).
 */
export function formatAttendanceRateFr(rate: number): string {
  return `${rate.toFixed(1)} %`;
}

/** French placeholder for a field with nothing recorded — this phase's own spec names this exact wording. */
export const NOT_RECORDED_FR = "Non renseigné";
