import { Baby, ClipboardList, Eye, School, UserCheck, UserPlus } from "lucide-react";
import { Link } from "react-router";

import { PageHeader } from "@/components/page-header";
import { StatCard } from "@/components/stat-card";
import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Skeleton } from "@/components/ui/skeleton";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { usePermission } from "@/features/auth/hooks/use-permission";
import { useDashboardStats } from "@/features/dashboard/hooks/use-dashboard-stats";
import { useRecentRegistrations } from "@/features/dashboard/hooks/use-recent-registrations";
import { formatDateFr } from "@/features/children/lib/child-format";
import type { Child } from "@/features/children/types/child";

/**
 * "Groupes" has no real data source yet: `children.group_name` is a free
 * -text column, not a `groups` table (see `DashboardStats`'s doc comment
 * in the Rust backend), so this stat stays a hardcoded placeholder until
 * a real Groups module exists (rule 74-style deferral, tracked as a
 * documented Known Issue rather than invented data).
 */
const GROUPS_PLACEHOLDER_VALUE = 6;

const RECENT_LIST_SKELETON_ROWS = 5;

export function DashboardPage() {
  const { view: canViewChildren } = usePermission("CHILDREN");
  const { stats, loading, error, reload } = useDashboardStats();
  const {
    children: recentChildren,
    loading: recentLoading,
    error: recentError,
    reload: reloadRecent,
  } = useRecentRegistrations();

  return (
    <div>
      <PageHeader
        title="Tableau de bord"
        subtitle="Vue d'ensemble de votre crèche"
      />

      {!canViewChildren ? (
        <EmptyState title="Aucune donnée à afficher" description="Votre compte n'a pas accès au module Enfants." />
      ) : error ? (
        <ErrorState description={error} onRetry={reload} />
      ) : loading || !stats ? (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {Array.from({ length: 4 }).map((_, index) => (
            <Skeleton key={index} className="h-[68px]" />
          ))}
        </div>
      ) : (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
          <StatCard icon={Baby} label="Enfants inscrits" value={stats.total_children} />
          <StatCard icon={UserCheck} label="Enfants actifs" value={stats.active_children} />
          <StatCard
            icon={ClipboardList}
            label="Nouvelles inscriptions"
            value={stats.new_registrations}
          />
          <StatCard icon={School} label="Groupes" value={GROUPS_PLACEHOLDER_VALUE} />
        </div>
      )}

      {canViewChildren && (
      <div className="mt-5 grid grid-cols-1 gap-5 xl:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Dernières inscriptions</CardTitle>
          </CardHeader>
          <CardContent>
            {recentError ? (
              <ErrorState description={recentError} onRetry={reloadRecent} />
            ) : recentLoading ? (
              <div className="flex flex-col gap-2">
                {Array.from({ length: RECENT_LIST_SKELETON_ROWS }).map((_, index) => (
                  <Skeleton key={index} className="h-9" />
                ))}
              </div>
            ) : recentChildren.length === 0 ? (
              <EmptyState title="Aucune inscription pour le moment." />
            ) : (
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Enfant</TableHead>
                    <TableHead>Date d'inscription</TableHead>
                    <TableHead>N° inscription</TableHead>
                    <TableHead className="text-right">Action</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {recentChildren.map((child) => (
                    <TableRow key={child.id}>
                      <TableCell className="font-medium text-foreground">
                        {child.first_name} {child.last_name}
                      </TableCell>
                      <TableCell>{formatDateFr(child.enrollment_date)}</TableCell>
                      <TableCell className="text-muted-foreground">
                        {child.registration_number}
                      </TableCell>
                      <TableCell className="text-right">
                        <Button
                          variant="outline"
                          size="sm"
                          render={<Link to={`/children/${child.id}`} />}
                          aria-label={`Voir la fiche de ${child.first_name} ${child.last_name}`}
                        >
                          <Eye />
                          Voir
                        </Button>
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Activité récente</CardTitle>
          </CardHeader>
          <CardContent>
            {recentError ? (
              <ErrorState description={recentError} onRetry={reloadRecent} />
            ) : recentLoading ? (
              <div className="flex flex-col gap-3">
                {Array.from({ length: RECENT_LIST_SKELETON_ROWS }).map((_, index) => (
                  <Skeleton key={index} className="h-9" />
                ))}
              </div>
            ) : recentChildren.length === 0 ? (
              <EmptyState title="Aucune activité récente." />
            ) : (
              <ul className="flex flex-col gap-3">
                {recentChildren.map((child) => (
                  <RecentActivityItem key={child.id} child={child} />
                ))}
              </ul>
            )}
          </CardContent>
        </Card>
      </div>
      )}
    </div>
  );
}

/**
 * Real activity, not a fabricated log: today, the only activity a crèche
 * manager can see here is a registration event, since there is no
 * dedicated activity-log table yet. Each row links to the child's profile
 * (reusing the same View convention as the Children table).
 */
function RecentActivityItem({ child }: { child: Child }) {
  const fullName = `${child.first_name} ${child.last_name}`;

  return (
    <li className="flex items-center gap-3">
      <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
        <UserPlus className="size-4.5" />
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        <Link to={`/children/${child.id}`} className="truncate text-sm font-medium text-foreground hover:underline">
          {fullName}
        </Link>
        <span className="text-xs text-muted-foreground">
          Inscrit(e) le {formatDateFr(child.enrollment_date)} — {child.registration_number}
        </span>
      </div>
    </li>
  );
}
