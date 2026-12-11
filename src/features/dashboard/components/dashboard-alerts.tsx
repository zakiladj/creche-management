import { AlertOctagon, AlertTriangle, BellRing, CheckCircle2, Info } from "lucide-react";
import { Link } from "react-router";

import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import { alertPresentation } from "../lib/dashboard-format";
import type { DashboardAlertSeverity, DashboardAlerts } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

const SEVERITY: Record<DashboardAlertSeverity, { accent: string; icon: typeof Info; label: string }> = {
  CRITICAL: { accent: "red", icon: AlertOctagon, label: "Critique" },
  WARNING: { accent: "amber", icon: AlertTriangle, label: "Attention" },
  INFO: { accent: "blue", icon: Info, label: "Information" },
};

/**
 * "Alertes & actions rapides": only conditions that really hold right now,
 * each linking to the existing screen that resolves it. Computed read-only
 * by the backend, per the caller's own permissions — no notification row
 * is ever created from here.
 */
export function DashboardAlertsCard({ widget }: { widget: DashboardWidget<DashboardAlerts> }) {
  const items = widget.data?.items ?? [];
  return (
    <DashboardWidgetCard title="Alertes" icon={BellRing} accent="amber" status={widget.status} onRetry={widget.reload} skeletonHeight={140}>
      {items.length === 0 ? (
        <div data-accent="green" className="flex flex-col items-center gap-2 px-4 py-6 text-center">
          <CheckCircle2 className="dash-accent-text size-6" aria-hidden />
          <p className="text-sm font-medium text-foreground">Aucune alerte</p>
          <p className="text-xs text-muted-foreground">Tout est à jour pour le moment.</p>
        </div>
      ) : (
        <ul className="flex flex-col gap-1.5">
          {items.map((alert) => {
            const view = alertPresentation(alert);
            const severity = SEVERITY[alert.severity];
            const Icon = severity.icon;
            return (
              <li key={alert.kind}>
                <Link to={view.to} data-accent={severity.accent} className="dash-interactive flex items-center gap-2.5 rounded-lg border p-2">
                  <span className="dash-accent-icon flex size-8 shrink-0 items-center justify-center rounded-md">
                    <Icon className="size-4" aria-hidden />
                    <span className="sr-only">{severity.label}</span>
                  </span>
                  <span className="flex min-w-0 flex-col">
                    <span className="truncate text-sm font-medium text-foreground">{view.title}</span>
                    <span className="truncate text-xs text-muted-foreground">{view.hint}</span>
                  </span>
                </Link>
              </li>
            );
          })}
        </ul>
      )}
    </DashboardWidgetCard>
  );
}
