import { AlertTriangle, CheckCircle2, ListChecks, XCircle } from "lucide-react";

import { StatCard } from "@/components/stat-card";
import { Skeleton } from "@/components/ui/skeleton";

import type { ChildSubscriptionOverviewStatistics } from "../types/subscription";

interface SubscriptionStatisticsProps {
  statistics: ChildSubscriptionOverviewStatistics | null;
  loading: boolean;
}

/**
 * Statistics header for the Subscription Monitoring page (Phase 10.6):
 * Total/🟢 Actifs/🟠 Expirent bientôt/🔴 Expirés, reusing the existing
 * shared `StatCard` (rule 26) — never a one-off card layout. Computed
 * from the exact same "current subscription per child" dataset as the
 * table below it (see `ChildSubscriptionOverviewStatistics`'s own doc
 * comment), so these counts can never drift from what the list itself
 * would show with every filter cleared.
 */
export function SubscriptionStatistics({ statistics, loading }: SubscriptionStatisticsProps) {
  if (loading || statistics === null) {
    return (
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        {Array.from({ length: 4 }, (_, index) => (
          <Skeleton key={index} className="h-[70px] w-full" />
        ))}
      </div>
    );
  }

  return (
    <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <StatCard icon={ListChecks} label="Total abonnements" value={statistics.total} />
      <StatCard icon={CheckCircle2} label="🟢 Actifs" value={statistics.active} />
      <StatCard icon={AlertTriangle} label="🟠 Expirent bientôt" value={statistics.expiring_soon} />
      <StatCard icon={XCircle} label="🔴 Expirés" value={statistics.expired} />
    </div>
  );
}
