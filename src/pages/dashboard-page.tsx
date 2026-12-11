import { useEffect, useMemo, useState } from "react";
import { Baby, ClipboardList, Gauge, School, UserCheck, Wallet } from "lucide-react";

import { useAuth } from "@/features/auth/context/auth-context";
import { canView } from "@/features/auth/lib/permissions";
import {
  getDashboardActivity,
  getDashboardAlerts,
  getDashboardAttendance,
  getDashboardChildren,
  getDashboardEnrollmentTrend,
  getDashboardFinance,
  getDashboardGroups,
} from "@/features/dashboard/api/dashboard-overview-api";
import { DashboardAlertsCard } from "@/features/dashboard/components/dashboard-alerts";
import { DashboardHeader } from "@/features/dashboard/components/dashboard-header";
import { RecentActivity, RecentRegistrations, UpcomingBirthdays } from "@/features/dashboard/components/dashboard-lists";
import { EnrollmentTrendChart } from "@/features/dashboard/components/enrollment-trend-chart";
import { FinancialSummary } from "@/features/dashboard/components/financial-summary";
import { GroupDistributionChart } from "@/features/dashboard/components/group-distribution-chart";
import { KpiCard } from "@/features/dashboard/components/kpi-card";
import { QuickActions } from "@/features/dashboard/components/quick-actions";
import { WeeklyAttendanceChart } from "@/features/dashboard/components/weekly-attendance-chart";
import { useDashboardWidget } from "@/features/dashboard/hooks/use-dashboard-widget";
import { computeDelta, formatDelta, formatPercent } from "@/features/dashboard/lib/dashboard-format";
import type { TrendMonths } from "@/features/dashboard/types/dashboard-overview";
import { formatPriceFr } from "@/features/finance/lib/finance-format";
import "@/features/dashboard/styles/dashboard.css";

/**
 * Executive dashboard. Every widget loads independently from its own
 * read-only, permission-checked command, so one failing or restricted
 * widget never blocks the others. Nothing is polled: data loads on open
 * and on the explicit "Actualiser" button.
 */
export function DashboardPage() {
  const { user } = useAuth();
  const [months, setMonths] = useState<TrendMonths>(6);
  const isAdmin = user?.role === "ADMIN";

  const children = useDashboardWidget(getDashboardChildren, canView(user, "CHILDREN"));
  const trend = useDashboardWidget(() => getDashboardEnrollmentTrend(months), canView(user, "CHILDREN"), [months]);
  const attendance = useDashboardWidget(getDashboardAttendance, canView(user, "ATTENDANCE"));
  const groups = useDashboardWidget(getDashboardGroups, canView(user, "CLASSES"));
  const finance = useDashboardWidget(getDashboardFinance, canView(user, "FINANCE"));
  const alerts = useDashboardWidget(getDashboardAlerts, user !== null);
  const activity = useDashboardWidget(getDashboardActivity, isAdmin);

  const widgets = [children, trend, attendance, groups, finance, alerts, activity];
  const settled = widgets.every((w) => w.status !== "loading" && !w.refreshing);
  const refreshing = widgets.some((w) => w.refreshing);
  const [updatedAt, setUpdatedAt] = useState<Date | null>(null);
  useEffect(() => {
    if (settled) setUpdatedAt(new Date());
  }, [settled]);

  const now = useMemo(() => new Date(), [updatedAt]);
  const refreshAll = () => widgets.forEach((w) => w.status !== "restricted" && w.reload());

  const c = children.data;
  const a = attendance.data;
  const g = groups.data;
  const f = finance.data;
  const delta = c ? computeDelta(c.new_this_month, c.new_previous_month) : null;

  return (
    <div className="dashboard-root">
      <DashboardHeader now={now} updatedAt={updatedAt} refreshing={refreshing} onRefresh={refreshAll} />

      <section aria-label="Indicateurs clés" className="grid grid-cols-2 gap-3 xl:grid-cols-3 2xl:grid-cols-6">
        <KpiCard index={0} label="Enfants inscrits" icon={Baby} accent="blue" status={children.status} value={String(c?.active_children ?? 0)} detail={c ? `${c.total_children} enregistrés au total` : undefined} to="/children" />
        <KpiCard index={1} label="Présents aujourd'hui" icon={UserCheck} accent="teal" status={attendance.status} value={a ? `${a.present} / ${a.expected_children}` : "0"} detail={a ? (a.not_recorded > 0 ? `${a.not_recorded} non saisi${a.not_recorded > 1 ? "s" : ""}` : "Présences complètes") : undefined} to="/attendance" />
        <KpiCard index={2} label="Groupes actifs" icon={School} accent="violet" status={groups.status} value={String(g?.groups.length ?? 0)} detail={g ? (g.full_groups > 0 ? `${g.full_groups} complet${g.full_groups > 1 ? "s" : ""}` : "Places disponibles") : undefined} to="/groups" />
        <KpiCard index={3} label="Paiements en attente" icon={Wallet} accent="amber" status={finance.status} value={String(f?.pending_payments_count ?? 0)} detail={f ? (f.pending_payments_count > 0 ? `${formatPriceFr(f.pending_payments_amount)} restant` : "Tout est soldé") : undefined} to="/finance/transactions" />
        <KpiCard index={4} label="Taux d'occupation" icon={Gauge} accent="cyan" status={groups.status} value={formatPercent(g?.occupancy_percent ?? null)} detail={g ? (g.total_capacity > 0 ? `${g.occupied_places} / ${g.total_capacity} places` : "Capacité non définie") : undefined} to="/groups" />
        <KpiCard index={5} label="Nouvelles inscriptions" icon={ClipboardList} accent="green" status={children.status} value={String(c?.new_this_month ?? 0)} detail={delta ? `${formatDelta(delta, "mois dernier")}` : undefined} trend={delta?.direction} to="/children" />
      </section>

      <div className="mt-4 grid grid-cols-1 gap-4 xl:grid-cols-3">
        <div className="xl:col-span-2">
          <EnrollmentTrendChart widget={trend} months={months} onMonthsChange={setMonths} />
        </div>
        <DashboardAlertsCard widget={alerts} />
      </div>

      <div className="mt-4 grid grid-cols-1 gap-4 xl:grid-cols-3">
        <WeeklyAttendanceChart widget={attendance} />
        <GroupDistributionChart widget={groups} />
        <FinancialSummary widget={finance} />
      </div>

      <div className="mt-4 grid grid-cols-1 gap-4 xl:grid-cols-3">
        <RecentRegistrations widget={children} />
        {isAdmin ? <RecentActivity widget={activity} /> : <UpcomingBirthdays widget={children} />}
        {isAdmin ? <UpcomingBirthdays widget={children} /> : <QuickActions />}
      </div>

      {isAdmin && (
        <div className="mt-4">
          <QuickActions />
        </div>
      )}
    </div>
  );
}
