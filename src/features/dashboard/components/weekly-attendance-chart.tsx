import { CalendarCheck } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import { attendanceDayState, DAY_STATE_LABELS, niceScale, weekdayShortFr } from "../lib/dashboard-format";
import type { DashboardAttendance } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

const WIDTH = 520;
const HEIGHT = 200;
const PAD = { left: 30, right: 8, top: 12, bottom: 26 };

/**
 * "Présences de la semaine" (Monday → Sunday). A day nobody filled in
 * ("Non saisi") is drawn differently from a day with real zeros, and from
 * a weekday the crèche evidently does not open — never all as an empty bar.
 */
export function WeeklyAttendanceChart({ widget }: { widget: DashboardWidget<DashboardAttendance> }) {
  const data = widget.data;
  const week = data?.week ?? [];
  const anyRecorded = week.some((d) => d.recorded > 0);
  const scale = niceScale(Math.max(0, ...week.map((d) => d.present + d.absent + d.excused)));
  const plotW = WIDTH - PAD.left - PAD.right;
  const plotH = HEIGHT - PAD.top - PAD.bottom;
  const slot = plotW / 7;
  const barW = Math.min(30, slot * 0.55);
  const y = (v: number) => PAD.top + plotH - (v / scale.max) * plotH;

  return (
    <DashboardWidgetCard title="Présences de la semaine" icon={CalendarCheck} accent="teal" status={widget.status} onRetry={widget.reload} skeletonHeight={HEIGHT} restrictedMessage="Votre compte n'a pas accès au module Présences.">
      {data && (
        <div className="flex flex-col gap-2">
          <p className="text-xs text-muted-foreground">
            Aujourd'hui : <strong className="text-foreground">{data.present}</strong> présent{data.present > 1 ? "s" : ""} sur {data.expected_children} attendu{data.expected_children > 1 ? "s" : ""}
            {data.not_recorded > 0 ? ` · ${data.not_recorded} non saisi${data.not_recorded > 1 ? "s" : ""}` : ""}.
          </p>
          {!anyRecorded ? (
            <EmptyState icon={CalendarCheck} title="Aucune présence saisie cette semaine" description="Le graphique apparaîtra dès la première saisie." />
          ) : (
            <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="h-auto w-full" role="img" aria-label={`Présences de la semaine : ${week.map((d) => `${weekdayShortFr(d.date)} ${attendanceDayState(d) === "recorded" ? `${d.present} présents` : DAY_STATE_LABELS[attendanceDayState(d)]}`).join(", ")}`}>
              {scale.ticks.map((tick) => (
                <g key={tick}>
                  <line x1={PAD.left} x2={WIDTH - PAD.right} y1={y(tick)} y2={y(tick)} stroke="var(--dash-grid)" strokeDasharray={tick === 0 ? undefined : "3 4"} />
                  <text x={PAD.left - 6} y={y(tick) + 3} textAnchor="end" fontSize="10" fill="var(--muted-foreground)">{tick}</text>
                </g>
              ))}
              {week.map((d, i) => {
                const cx = PAD.left + slot * i + slot / 2;
                const state = attendanceDayState(d);
                const parts = [
                  { value: d.present, color: "var(--dash-teal)", label: "présents" },
                  { value: d.excused, color: "var(--dash-amber)", label: "excusés" },
                  { value: d.absent, color: "var(--dash-red)", label: "absents" },
                ];
                let acc = 0;
                return (
                  <g key={d.date}>
                    <title>{state === "recorded" ? `${weekdayShortFr(d.date)} : ${d.present} présents, ${d.excused} excusés, ${d.absent} absents` : `${weekdayShortFr(d.date)} : ${DAY_STATE_LABELS[state]}`}</title>
                    {state === "recorded" ? (
                      parts.map((part) => {
                        if (part.value === 0) return null;
                        const top = y(acc + part.value);
                        const h = y(acc) - top;
                        acc += part.value;
                        return <rect key={part.label} x={cx - barW / 2} y={top} width={barW} height={h} rx={2} fill={part.color} className="dash-bar" style={{ animationDelay: `${i * 25}ms` }} />;
                      })
                    ) : state === "unrecorded" ? (
                      <rect x={cx - barW / 2} y={y(Math.max(1, scale.max * 0.12))} width={barW} height={y(0) - y(Math.max(1, scale.max * 0.12))} rx={3} fill="none" stroke="var(--muted-foreground)" strokeDasharray="3 3" opacity="0.6" />
                    ) : (
                      <line x1={cx - 8} x2={cx + 8} y1={y(0) - 6} y2={y(0) - 6} stroke="var(--muted-foreground)" opacity="0.35" strokeWidth="2" strokeLinecap="round" />
                    )}
                    <text x={cx} y={HEIGHT - 8} textAnchor="middle" fontSize="10" fontWeight={d.is_today ? 700 : 400} fill={d.is_today ? "var(--foreground)" : "var(--muted-foreground)"}>{weekdayShortFr(d.date)}</text>
                    {d.is_today && <circle cx={cx} cy={HEIGHT - 1} r="1.8" fill="var(--dash-teal)" />}
                  </g>
                );
              })}
            </svg>
          )}
          <ul className="flex flex-wrap gap-x-3 gap-y-1 text-[11px] text-muted-foreground">
            <LegendItem color="var(--dash-teal)" label="Présents (dont retards)" />
            <LegendItem color="var(--dash-amber)" label="Excusés" />
            <LegendItem color="var(--dash-red)" label="Absents" />
            <li className="flex items-center gap-1">
              <span className="inline-block h-2.5 w-2.5 rounded-sm border border-dashed border-muted-foreground" aria-hidden />
              Non saisi
            </li>
          </ul>
        </div>
      )}
    </DashboardWidgetCard>
  );
}

function LegendItem({ color, label }: { color: string; label: string }) {
  return (
    <li className="flex items-center gap-1">
      <span className="inline-block size-2.5 rounded-sm" style={{ background: color }} aria-hidden />
      {label}
    </li>
  );
}
