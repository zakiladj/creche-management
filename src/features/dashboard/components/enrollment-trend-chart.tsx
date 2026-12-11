import { useState } from "react";
import { TrendingUp } from "lucide-react";

import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/empty-state";
import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import { formatTrendMonth, niceScale, trendSummary } from "../lib/dashboard-format";
import type { EnrollmentTrend, TrendMonths } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

const WIDTH = 520;
const HEIGHT = 200;
const PAD = { left: 30, right: 12, top: 14, bottom: 26 };
const PERIODS: TrendMonths[] = [3, 6, 12];

interface Props {
  widget: DashboardWidget<EnrollmentTrend>;
  months: TrendMonths;
  onMonthsChange: (months: TrendMonths) => void;
}

/**
 * "Évolution des inscriptions": new registrations per calendar month
 * (children by `enrollment_date`, any status). Hand-rolled SVG — chart.js
 * stays out of the startup bundle (rule 133).
 */
export function EnrollmentTrendChart({ widget, months, onMonthsChange }: Props) {
  const [hovered, setHovered] = useState<number | null>(null);
  const points = widget.data?.points ?? [];
  const { total, best } = trendSummary(points);
  const scale = niceScale(Math.max(0, ...points.map((p) => p.new_registrations)));
  const plotW = WIDTH - PAD.left - PAD.right;
  const plotH = HEIGHT - PAD.top - PAD.bottom;
  const x = (i: number) => PAD.left + (points.length === 1 ? plotW / 2 : (i / (points.length - 1)) * plotW);
  const y = (v: number) => PAD.top + plotH - (v / scale.max) * plotH;
  const line = points.map((p, i) => `${i === 0 ? "M" : "L"}${x(i).toFixed(1)},${y(p.new_registrations).toFixed(1)}`).join(" ");
  const area = points.length > 0 ? `${line} L${x(points.length - 1).toFixed(1)},${y(0)} L${x(0).toFixed(1)},${y(0)} Z` : "";
  const withYear = months > 6;

  return (
    <DashboardWidgetCard
      title="Évolution des inscriptions"
      icon={TrendingUp}
      accent="blue"
      status={widget.status}
      onRetry={widget.reload}
      skeletonHeight={HEIGHT}
      action={
        <div className="flex gap-1" role="group" aria-label="Période">
          {PERIODS.map((value) => (
            <Button key={value} size="xs" variant={value === months ? "default" : "outline"} aria-pressed={value === months} onClick={() => onMonthsChange(value)}>
              {value} mois
            </Button>
          ))}
        </div>
      }
    >
      {total === 0 ? (
        <EmptyState icon={TrendingUp} title="Aucune inscription sur cette période" description="Les nouvelles inscriptions apparaîtront ici." />
      ) : (
        <div className="flex flex-col gap-2">
          <p className="text-xs text-muted-foreground">
            Nouvelles inscriptions par mois — {total} au total{best ? `, pic en ${formatTrendMonth(best.month, true)} (${best.new_registrations})` : ""}.
          </p>
          <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="h-auto w-full" role="img" aria-label={`Inscriptions par mois : ${points.map((p) => `${formatTrendMonth(p.month, true)} ${p.new_registrations}`).join(", ")}`} data-accent="blue">
            {scale.ticks.map((tick) => (
              <g key={tick}>
                <line x1={PAD.left} x2={WIDTH - PAD.right} y1={y(tick)} y2={y(tick)} stroke="var(--dash-grid)" strokeDasharray={tick === 0 ? undefined : "3 4"} />
                <text x={PAD.left - 6} y={y(tick) + 3} textAnchor="end" fontSize="10" fill="var(--muted-foreground)">{tick}</text>
              </g>
            ))}
            <path d={area} fill="var(--dash-blue)" opacity="0.12" />
            <path key={`${months}-${points.length}`} d={line} fill="none" stroke="var(--dash-blue)" strokeWidth="2.5" strokeLinejoin="round" strokeLinecap="round" className="dash-line" pathLength={600} style={{ ["--dash-length" as string]: 600 }} />
            {points.map((p, i) => (
              <g key={p.month} onMouseEnter={() => setHovered(i)} onMouseLeave={() => setHovered(null)}>
                <circle cx={x(i)} cy={y(p.new_registrations)} r={hovered === i ? 5 : 3.5} fill="var(--card)" stroke="var(--dash-blue)" strokeWidth="2" style={{ transition: "r 150ms ease" }} />
                <rect x={x(i) - 14} y={PAD.top} width={28} height={plotH} fill="transparent" />
                <title>{`${formatTrendMonth(p.month, true)} : ${p.new_registrations} inscription${p.new_registrations > 1 ? "s" : ""}${p.is_current_month ? " (mois en cours)" : ""}`}</title>
                {(hovered === i || points.length <= 6) && (
                  <text x={x(i)} y={y(p.new_registrations) - 9} textAnchor="middle" fontSize="11" fontWeight="600" fill="var(--foreground)">{p.new_registrations}</text>
                )}
                {(points.length <= 6 || i % 2 === points.length % 2 || hovered === i) && (
                  <text x={x(i)} y={HEIGHT - 8} textAnchor="middle" fontSize="10" fill="var(--muted-foreground)">
                    {formatTrendMonth(p.month, withYear)}
                    {p.is_current_month ? "*" : ""}
                  </text>
                )}
              </g>
            ))}
          </svg>
          <p className="text-[11px] text-muted-foreground">* mois en cours, non terminé.</p>
        </div>
      )}
    </DashboardWidgetCard>
  );
}
