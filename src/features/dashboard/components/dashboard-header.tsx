import { CalendarDays } from "lucide-react";

import { formatLongDateFr } from "../lib/dashboard-format";
import { RefreshButton } from "./dashboard-widget-card";

interface DashboardHeaderProps {
  now: Date;
  /** `null` until every widget has settled at least once. */
  updatedAt: Date | null;
  refreshing: boolean;
  onRefresh: () => void;
}

function formatTime(date: Date): string {
  return `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}

export function DashboardHeader({ now, updatedAt, refreshing, onRefresh }: DashboardHeaderProps) {
  return (
    <div className="mb-4 flex flex-wrap items-end justify-between gap-3">
      <div className="flex flex-col gap-1">
        <h2 className="text-xl font-semibold tracking-tight text-foreground">Tableau de bord</h2>
        <p className="text-sm text-muted-foreground">Vue d'ensemble de votre crèche</p>
      </div>
      <div className="flex items-center gap-3">
        <div className="flex flex-col items-end text-xs text-muted-foreground">
          <span className="flex items-center gap-1.5 text-sm font-medium capitalize text-foreground">
            <CalendarDays className="size-4 text-muted-foreground" aria-hidden />
            {formatLongDateFr(now)}
          </span>
          <span aria-live="polite">{updatedAt ? `Actualisé à ${formatTime(updatedAt)}` : "Chargement…"}</span>
        </div>
        <RefreshButton onClick={onRefresh} refreshing={refreshing} />
      </div>
    </div>
  );
}
