import type { ScheduleApiError } from "../types/schedule";

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from every other feature's own `formatDateFr` — same
 * deliberate tradeoff already made repeatedly in this project.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

function toIsoDate(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

function parseIsoDate(iso: string): Date {
  const [year, month, day] = iso.split("-").map(Number);
  return new Date(year, month - 1, day);
}

function addDays(iso: string, days: number): string {
  const date = parseIsoDate(iso);
  date.setDate(date.getDate() + days);
  return toIsoDate(date);
}

/** Builds today's date as a local ISO string — never `toISOString()` (UTC, can shift near midnight). Same convention every other feature's own `todayIsoDate` already uses. */
export function todayIsoDate(): string {
  return toIsoDate(new Date());
}

export interface WeekRange {
  date_from: string;
  date_to: string;
}

/**
 * Sunday → Saturday of the week containing `anchorIso` — the
 * **Planning module's own** canonical week convention, deliberately
 * different from Reports' Monday→Sunday convention
 * (`reports/lib/period-presets.ts::weekRangeContaining`, `CLAUDE.md`
 * rule 105, left untouched). This file was already a from-scratch
 * duplicate of that one (that feature's own file is off-limits to
 * import across features, same tradeoff this project makes
 * repeatedly for small, stable date helpers), so changing Planning's
 * own week start here can never affect Reports.
 *
 * `Date.prototype.getDay()` already returns `0` for Sunday, so the
 * "days since the start of the week" value needs no adjustment (unlike
 * the Monday-start version, which had to remap Sunday from `0` to `6`).
 */
export function weekRangeContaining(anchorIso: string): WeekRange {
  const date = parseIsoDate(anchorIso);
  const daysSinceSunday = date.getDay(); // 0 = Sunday, already "days since Sunday"
  const sunday = addDays(anchorIso, -daysSinceSunday);
  const saturday = addDays(sunday, 6);
  return { date_from: sunday, date_to: saturday };
}

/** Shifts a `WeekRange` by whole weeks (±1 for Previous/Next week navigation). */
export function shiftWeek(range: WeekRange, weeks: number): WeekRange {
  return { date_from: addDays(range.date_from, weeks * 7), date_to: addDays(range.date_to, weeks * 7) };
}

/** Every date in `[date_from, date_to]`, inclusive, as ISO strings — bounded to one week (7 entries) by every caller in this feature. */
export function datesInRange(range: WeekRange): string[] {
  const dates: string[] = [];
  let cursor = range.date_from;
  while (cursor <= range.date_to) {
    dates.push(cursor);
    cursor = addDays(cursor, 1);
  }
  return dates;
}

/** French weekday labels, Sunday → Saturday — the Planning module's own canonical week convention (Reports keeps its own, separate Monday→Sunday convention, unaffected). Order matches `weekRangeContaining`'s own `date_from`-first day exactly. */
export const WEEKDAY_LABELS_FR = ["Dimanche", "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi"];

/** "Semaine du DD/MM au DD/MM/YYYY" — the week navigator's own label. */
export function formatWeekRangeFr(range: WeekRange): string {
  return `Semaine du ${formatDateFr(range.date_from)} au ${formatDateFr(range.date_to)}`;
}

/**
 * Exact backend validation text for the two conflict rules (see
 * `schedule_entry_service.rs`'s own `CLASS_CONFLICT_MESSAGE`/
 * `EMPLOYEE_CONFLICT_MESSAGE` constants) — internal messages stay
 * English (rule 5); this is the one place that maps them to the
 * French-facing text this phase's own spec named, mirroring every
 * other feature's own `toErrorMessage` pattern (e.g.
 * `DeleteSubscriptionPlanDialog`'s FK-blocked-delete mapping).
 */
export function toScheduleErrorMessage(error: unknown): string {
  const apiError = error as Partial<ScheduleApiError> | undefined;
  const message = apiError?.message;

  if (message === "a schedule conflict exists for this class at this date and time") {
    return "Conflit d'horaire pour cette classe.";
  }
  if (message === "this employee already has a conflicting activity at this date and time") {
    return "Cet employé est déjà affecté à une autre activité sur ce créneau.";
  }
  if (apiError?.kind === "Validation" && typeof message === "string") {
    return message;
  }
  return "Une erreur inattendue est survenue.";
}
