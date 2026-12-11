import { School } from "lucide-react";
import { Link } from "react-router";

import { EmptyState } from "@/components/empty-state";
import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import { formatPercent, groupColor } from "../lib/dashboard-format";
import type { DashboardGroups } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

const RADIUS = 52;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

/** "Répartition par groupe": real group names, ACTIVE children only. */
export function GroupDistributionChart({ widget }: { widget: DashboardWidget<DashboardGroups> }) {
  const data = widget.data;
  const unassigned = data?.unassigned_active_children ?? 0;
  const total = (data?.occupied_places ?? 0) + unassigned;
  const slices = [
    ...(data?.groups ?? []).map((g, i) => ({ key: `g${g.group_id}`, label: g.name, value: g.children_count, color: groupColor(i) })),
    ...(unassigned > 0 ? [{ key: "none", label: "Sans groupe", value: unassigned, color: "var(--dash-track)" }] : []),
  ];
  let offset = 0;

  return (
    <DashboardWidgetCard
      title="Répartition par groupe"
      icon={School}
      accent="violet"
      status={widget.status}
      onRetry={widget.reload}
      skeletonHeight={200}
      restrictedMessage="Votre compte n'a pas accès au module Groupes."
      action={<Link to="/groups" className="text-xs font-medium text-primary hover:underline">Voir les groupes</Link>}
    >
      {!data || data.groups.length === 0 ? (
        <EmptyState icon={School} title="Aucun groupe créé" description="Créez un groupe pour voir la répartition des enfants." />
      ) : (
        <div className="flex items-center gap-4">
          <svg viewBox="0 0 140 140" className="size-32 shrink-0" role="img" aria-label={`Répartition de ${total} enfants actifs : ${slices.map((s) => `${s.label} ${s.value}`).join(", ")}`}>
            <circle cx="70" cy="70" r={RADIUS} fill="none" stroke="var(--dash-track)" strokeWidth="16" />
            {total > 0 &&
              slices.map((slice) => {
                const length = (slice.value / total) * CIRCUMFERENCE;
                const circle = (
                  <circle key={slice.key} cx="70" cy="70" r={RADIUS} fill="none" stroke={slice.color} strokeWidth="16" strokeDasharray={`${Math.max(length - 1.5, 0)} ${CIRCUMFERENCE}`} strokeDashoffset={-offset} transform="rotate(-90 70 70)">
                    <title>{`${slice.label} : ${slice.value} enfant${slice.value > 1 ? "s" : ""}`}</title>
                  </circle>
                );
                offset += length;
                return circle;
              })}
            <text x="70" y="68" textAnchor="middle" fontSize="22" fontWeight="700" fill="var(--foreground)">{total}</text>
            <text x="70" y="84" textAnchor="middle" fontSize="9" fill="var(--muted-foreground)">enfants actifs</text>
          </svg>
          <ul className="flex min-w-0 flex-1 flex-col gap-1.5">
            {data.groups.map((group, index) => (
              <li key={group.group_id} className="flex flex-col gap-0.5">
                <div className="flex items-center justify-between gap-2 text-xs">
                  <span className="flex min-w-0 items-center gap-1.5">
                    <span className="inline-block size-2.5 shrink-0 rounded-sm" style={{ background: groupColor(index) }} aria-hidden />
                    <span className="truncate font-medium text-foreground">{group.name}</span>
                  </span>
                  <span className="shrink-0 tabular-nums text-muted-foreground">{group.children_count} / {group.capacity}</span>
                </div>
                <div className="h-1 overflow-hidden rounded-full" style={{ background: "var(--dash-track)" }} aria-hidden>
                  <div className="dash-meter h-full rounded-full" style={{ width: `${group.capacity > 0 ? Math.min(100, (group.children_count / group.capacity) * 100) : 0}%`, background: groupColor(index) }} />
                </div>
              </li>
            ))}
            {unassigned > 0 && (
              <li className="text-xs text-muted-foreground">{unassigned} enfant{unassigned > 1 ? "s" : ""} sans groupe</li>
            )}
            <li className="pt-1 text-[11px] text-muted-foreground">Occupation globale : {formatPercent(data.occupancy_percent)}</li>
          </ul>
        </div>
      )}
    </DashboardWidgetCard>
  );
}
