import type { TrendGranularity } from "../types/financial-report";

/** French labels for the backend-chosen trend granularity — internal values stay English (rule 45/52). */
export const TREND_GRANULARITY_LABELS: Record<TrendGranularity, string> = {
  DAILY: "Quotidien",
  WEEKLY: "Hebdomadaire",
  MONTHLY: "Mensuel",
};

/**
 * Formats one `FinancialTrendPoint.period_label` for the chart's
 * x-axis, depending on `granularity`: `DAILY`/`WEEKLY` are ISO dates
 * ("YYYY-MM-DD" -> "DD/MM"), `MONTHLY` is already "YYYY-MM" ->
 * "MM/YYYY". A `WEEKLY` point is the Monday *starting* that week —
 * prefixed accordingly so it is never mistaken for a single day.
 */
export function formatTrendLabel(periodLabel: string, granularity: TrendGranularity): string {
  if (granularity === "MONTHLY") {
    const [year, month] = periodLabel.split("-");
    return `${month}/${year}`;
  }

  const [, month, day] = periodLabel.split("-");
  const shortDate = `${day}/${month}`;
  return granularity === "WEEKLY" ? `Sem. ${shortDate}` : shortDate;
}
