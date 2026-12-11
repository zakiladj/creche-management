/**
 * Shared period-preset resolution for Subscription & Payment Reports
 * (Phase 12.2) — one place computing every "Aujourd'hui"/"Hier"/
 * "Date précise"/"Cette semaine"/"Semaine précédente"/"Semaine
 * choisie"/"Ce mois"/"Mois précédent"/"Mois choisi"/"Période
 * personnalisée" preset into a concrete ISO `{date_from, date_to}`
 * pair, so this logic is never duplicated across the Subscription
 * Report view and the Payment Report view (this phase's own explicit
 * "do not duplicate date-range calculation logic across multiple
 * components" rule).
 *
 * Deliberately **not** merged into the Phase 12.1
 * `report-format.ts`/`period-report-view.tsx` (Attendance's own,
 * simpler preset set) — this phase's own spec requires a materially
 * larger preset set (Hier, Semaine précédente, Semaine choisie, Mois
 * précédent, Mois choisi) that Phase 12.1 never needed, and touching
 * that already-shipped, already-working file to extend it would risk
 * the explicit "keep Attendance reports intact" directive for zero
 * benefit to Attendance itself. A small amount of duplication (the
 * Monday-start-of-week convention) between this file and
 * `report-format.ts` is the accepted, documented tradeoff — the same
 * one this project makes repeatedly for small, stable pieces of logic.
 *
 * Week boundaries are Monday → Sunday throughout, matching the
 * convention Phase 12.1 already established
 * (`report-format.ts::startOfWeekIso`) — not reinvented here.
 */

export type PeriodPreset =
  | "TODAY"
  | "YESTERDAY"
  | "EXACT_DATE"
  | "THIS_WEEK"
  | "PREVIOUS_WEEK"
  | "SELECTED_WEEK"
  | "THIS_MONTH"
  | "PREVIOUS_MONTH"
  | "SELECTED_MONTH"
  | "CUSTOM_RANGE";

export interface DateRange {
  date_from: string;
  date_to: string;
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

/** Builds today's date as a local ISO string — never `toISOString()` (UTC, can shift near midnight). */
export function todayIsoDate(): string {
  return toIsoDate(new Date());
}

/** Monday → Sunday of the week containing `anchorIso`. */
export function weekRangeContaining(anchorIso: string): DateRange {
  const date = parseIsoDate(anchorIso);
  const dayOfWeek = date.getDay(); // 0 = Sunday
  const daysSinceMonday = dayOfWeek === 0 ? 6 : dayOfWeek - 1;
  const monday = addDays(anchorIso, -daysSinceMonday);
  const sunday = addDays(monday, 6);
  return { date_from: monday, date_to: sunday };
}

/** 1st → last day of the month containing `anchorIso`. */
export function monthRangeContaining(anchorIso: string): DateRange {
  const date = parseIsoDate(anchorIso);
  const firstOfMonth = toIsoDate(new Date(date.getFullYear(), date.getMonth(), 1));
  const lastOfMonth = toIsoDate(new Date(date.getFullYear(), date.getMonth() + 1, 0));
  return { date_from: firstOfMonth, date_to: lastOfMonth };
}

/**
 * Resolves `preset` into a concrete ISO date range.
 * - `EXACT_DATE`/`SELECTED_WEEK`/`SELECTED_MONTH` require `selectedDate`.
 * - `CUSTOM_RANGE` requires `customFrom`/`customTo`.
 * Returns `null` when a required accompanying value is missing/blank
 * (e.g. the user hasn't picked a date yet) — the caller should treat
 * that as "not ready to query", never fall back to a fabricated range.
 */
export function resolvePeriodPreset(
  preset: PeriodPreset,
  params: { selectedDate?: string; customFrom?: string; customTo?: string },
): DateRange | null {
  const today = todayIsoDate();

  switch (preset) {
    case "TODAY":
      return { date_from: today, date_to: today };
    case "YESTERDAY": {
      const yesterday = addDays(today, -1);
      return { date_from: yesterday, date_to: yesterday };
    }
    case "EXACT_DATE":
      return params.selectedDate ? { date_from: params.selectedDate, date_to: params.selectedDate } : null;
    case "THIS_WEEK":
      return weekRangeContaining(today);
    case "PREVIOUS_WEEK":
      return weekRangeContaining(addDays(today, -7));
    case "SELECTED_WEEK":
      return params.selectedDate ? weekRangeContaining(params.selectedDate) : null;
    case "THIS_MONTH":
      return monthRangeContaining(today);
    case "PREVIOUS_MONTH": {
      const firstOfThisMonth = monthRangeContaining(today).date_from;
      return monthRangeContaining(addDays(firstOfThisMonth, -1));
    }
    case "SELECTED_MONTH":
      return params.selectedDate ? monthRangeContaining(params.selectedDate) : null;
    case "CUSTOM_RANGE":
      return params.customFrom && params.customTo ? { date_from: params.customFrom, date_to: params.customTo } : null;
  }
}

/** French labels for each preset — internal values stay English (rule 45/52). */
export const PERIOD_PRESET_LABELS: Record<PeriodPreset, string> = {
  TODAY: "Aujourd'hui",
  YESTERDAY: "Hier",
  EXACT_DATE: "Date précise",
  THIS_WEEK: "Cette semaine",
  PREVIOUS_WEEK: "Semaine précédente",
  SELECTED_WEEK: "Semaine choisie",
  THIS_MONTH: "Ce mois",
  PREVIOUS_MONTH: "Mois précédent",
  SELECTED_MONTH: "Mois choisi",
  CUSTOM_RANGE: "Entre deux dates",
};
