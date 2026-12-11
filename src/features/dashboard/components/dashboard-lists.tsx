import { Cake, History, UserPlus } from "lucide-react";
import { Link } from "react-router";

import { EmptyState } from "@/components/empty-state";
import { formatDateFr } from "@/features/children/lib/child-format";
import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import {
  describeActivity,
  formatBirthdayWhen,
  formatDayMonthFr,
  formatRelativeFr,
  formatTurningAge,
  initialsOf,
} from "../lib/dashboard-format";
import type { DashboardActivity, DashboardChildren } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

export function RecentRegistrations({ widget }: { widget: DashboardWidget<DashboardChildren> }) {
  const items = widget.data?.recent_registrations ?? [];
  return (
    <DashboardWidgetCard
      title="Dernières inscriptions"
      icon={UserPlus}
      accent="blue"
      status={widget.status}
      onRetry={widget.reload}
      skeletonHeight={170}
      restrictedMessage="Votre compte n'a pas accès au module Enfants."
      action={<Link to="/children" className="text-xs font-medium text-primary hover:underline">Voir tous</Link>}
    >
      {items.length === 0 ? (
        <EmptyState title="Aucune inscription pour le moment." />
      ) : (
        <ul className="flex flex-col divide-y">
          {items.map((child) => (
            <li key={child.child_id}>
              <Link to={`/children/${child.child_id}`} data-accent="blue" className="dash-interactive flex items-center gap-3 rounded-md px-1 py-2">
                <span className="dash-accent-icon flex size-8 shrink-0 items-center justify-center rounded-full text-xs font-semibold">
                  {initialsOf(`${child.first_name} ${child.last_name}`)}
                </span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="truncate text-sm font-medium text-foreground">{child.first_name} {child.last_name}</span>
                  <span className="truncate text-xs text-muted-foreground">{child.group_name ?? "Sans groupe"} · {child.registration_number}</span>
                </span>
                <span className="shrink-0 text-xs tabular-nums text-muted-foreground">{formatDateFr(child.enrollment_date)}</span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </DashboardWidgetCard>
  );
}

export function UpcomingBirthdays({ widget }: { widget: DashboardWidget<DashboardChildren> }) {
  const items = widget.data?.upcoming_birthdays ?? [];
  return (
    <DashboardWidgetCard title="Anniversaires à venir" icon={Cake} accent="violet" status={widget.status} onRetry={widget.reload} skeletonHeight={130} restrictedMessage="Votre compte n'a pas accès au module Enfants.">
      {items.length === 0 ? (
        <EmptyState icon={Cake} title="Aucun anniversaire dans les 30 prochains jours" />
      ) : (
        <ul className="flex flex-col divide-y">
          {items.map((birthday) => (
            <li key={birthday.child_id}>
              <Link to={`/children/${birthday.child_id}`} data-accent="violet" className="dash-interactive flex items-center gap-3 rounded-md px-1 py-2">
                <span className="dash-accent-icon flex size-8 shrink-0 items-center justify-center rounded-full"><Cake className="size-4" aria-hidden /></span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="truncate text-sm font-medium text-foreground">{birthday.first_name} {birthday.last_name}</span>
                  <span className="text-xs text-muted-foreground">{formatTurningAge(birthday.turning_age)} le {formatDayMonthFr(birthday.next_birthday)}</span>
                </span>
                <span className={`shrink-0 text-xs font-medium ${birthday.days_until <= 1 ? "text-(--dash-violet)" : "text-muted-foreground"}`}>{formatBirthdayWhen(birthday)}</span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </DashboardWidgetCard>
  );
}

/** Reuses the audit log, so it is shown to administrators only (rule 155). */
export function RecentActivity({ widget }: { widget: DashboardWidget<DashboardActivity> }) {
  const items = widget.data?.items ?? [];
  return (
    <DashboardWidgetCard
      title="Activité récente"
      icon={History}
      accent="cyan"
      status={widget.status}
      onRetry={widget.reload}
      skeletonHeight={170}
      restrictedMessage="L'historique d'activité est réservé aux administrateurs."
      action={<Link to="/activity-history" className="text-xs font-medium text-primary hover:underline">Tout voir</Link>}
    >
      {items.length === 0 ? (
        <EmptyState title="Aucune activité enregistrée." />
      ) : (
        <ul className="flex flex-col divide-y">
          {items.map((log) => (
            <li key={log.id} className="flex items-center gap-3 px-1 py-2">
              <span data-accent="cyan" className="dash-accent-icon flex size-8 shrink-0 items-center justify-center rounded-full text-xs font-semibold" aria-hidden>
                {initialsOf(log.full_name_snapshot)}
              </span>
              <span className="flex min-w-0 flex-1 flex-col">
                <span className="truncate text-sm font-medium text-foreground">{describeActivity(log)}</span>
                <span className="truncate text-xs text-muted-foreground">{log.full_name_snapshot}</span>
              </span>
              <span className="shrink-0 text-xs text-muted-foreground">{formatRelativeFr(log.created_at)}</span>
            </li>
          ))}
        </ul>
      )}
    </DashboardWidgetCard>
  );
}
