import { useMemo } from "react";
import { Bar } from "react-chartjs-2";

import { Skeleton } from "@/components/ui/skeleton";

import { BASE_CHART_OPTIONS, readColorToken } from "../lib/chart-setup";

/**
 * A single-series horizontal-value bar chart — Chart 2 ("Répartition
 * des recettes" by payment method, required) and the optional Chart 3
 * ("Recettes par classe") both reuse this one generic component rather
 * than two near-duplicate chart definitions. Revenue-only by design
 * (both breakdowns this phase implements are revenue compositions);
 * `labels`/`values` are already small, pre-aggregated arrays from the
 * backend — this component never aggregates anything itself.
 */
export function RevenueCompositionChart({ labels, values }: { labels: string[]; values: number[] }) {
  const barColor = readColorToken("--primary", "#2563eb");

  const data = useMemo(
    () => ({ labels, datasets: [{ label: "Recettes", data: values, backgroundColor: barColor, borderRadius: 4, maxBarThickness: 36 }] }),
    [labels, values, barColor],
  );

  return (
    <div className="h-64">
      <Bar
        data={data}
        options={{ ...BASE_CHART_OPTIONS, indexAxis: "y" as const, scales: { x: { beginAtZero: true } }, plugins: { legend: { display: false } } }}
      />
    </div>
  );
}

export function RevenueCompositionChartSkeleton() {
  return <Skeleton className="h-64 w-full" />;
}
