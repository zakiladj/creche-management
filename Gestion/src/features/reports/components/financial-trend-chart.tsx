import { useMemo } from "react";
import { Line } from "react-chartjs-2";

import { Skeleton } from "@/components/ui/skeleton";

import { BASE_CHART_OPTIONS, readColorToken } from "../lib/chart-setup";
import { formatTrendLabel } from "../lib/financial-report-format";
import type { FinancialTrendResult } from "../types/financial-report";

/**
 * "Évolution financière" — Chart 1 (required). A line chart of
 * Recettes/Dépenses over the selected period, already bucketed
 * server-side (daily/weekly/monthly, chosen by
 * `financial_report_service::choose_trend_granularity`) — this
 * component only ever renders the small point array it receives, it
 * never aggregates raw transactions itself.
 */
export function FinancialTrendChart({ trend }: { trend: FinancialTrendResult }) {
  const revenueColor = readColorToken("--success", "#16a34a");
  const expenseColor = readColorToken("--destructive", "#dc2626");

  const data = useMemo(
    () => ({
      labels: trend.points.map((point) => formatTrendLabel(point.period_label, trend.granularity)),
      datasets: [
        { label: "Recettes", data: trend.points.map((point) => point.revenue), borderColor: revenueColor, backgroundColor: revenueColor, tension: 0.15, pointRadius: 2 },
        { label: "Dépenses", data: trend.points.map((point) => point.expenses), borderColor: expenseColor, backgroundColor: expenseColor, tension: 0.15, pointRadius: 2 },
      ],
    }),
    [trend, revenueColor, expenseColor],
  );

  return (
    <div className="h-64">
      <Line
        data={data}
        options={{ ...BASE_CHART_OPTIONS, scales: { y: { beginAtZero: true } }, plugins: { legend: { position: "top" } } }}
      />
    </div>
  );
}

export function FinancialTrendChartSkeleton() {
  return <Skeleton className="h-64 w-full" />;
}
