import {
  Baby,
  CalendarClock,
  CalendarOff,
  CalendarRange,
  CheckCircle2,
  CircleDollarSign,
  Clock3,
  FileCheck,
  Hourglass,
  Sun,
  SunMedium,
  Wallet,
  XCircle,
} from "lucide-react";

import { StatCard } from "@/components/stat-card";

import { formatPriceFr } from "../lib/subscription-payment-report-format";
import type { SubscriptionReportSummary } from "../types/subscription-payment-report";

/**
 * Stat-card rows for the Subscription Report — reuses the existing
 * `StatCard` component (rule 26). Two rows: lifecycle/day-type/
 * children counts (exactly this phase's own suggested list), then the
 * payment-progress numbers for the same filtered population (useful
 * context, not duplicated effort — the same aggregate query already
 * computes both halves in one pass).
 */
export function SubscriptionReportSummaryCards({ summary }: { summary: SubscriptionReportSummary }) {
  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-8">
        <StatCard icon={CalendarRange} label="Total abonnements" value={summary.total_subscriptions} />
        <StatCard icon={CheckCircle2} label="Actifs" value={summary.active} />
        <StatCard icon={CalendarOff} label="Expirés" value={summary.expired} />
        <StatCard icon={Hourglass} label="À venir" value={summary.upcoming} />
        <StatCard icon={XCircle} label="Annulés" value={summary.cancelled} />
        <StatCard icon={SunMedium} label="Demi-journée" value={summary.half_day} />
        <StatCard icon={Sun} label="Journée complète" value={summary.full_day} />
        <StatCard icon={Baby} label="Enfants concernés" value={summary.distinct_children} />
      </div>
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
        <StatCard icon={CircleDollarSign} label="Total attendu" value={formatPriceFr(summary.total_expected_amount)} />
        <StatCard icon={Wallet} label="Total payé" value={formatPriceFr(summary.total_paid_amount)} />
        <StatCard icon={CalendarClock} label="Reste à payer" value={formatPriceFr(summary.total_remaining_amount)} />
        <StatCard icon={FileCheck} label="Payés" value={summary.paid_count} />
        <StatCard icon={Clock3} label="Partiellement payés" value={summary.partial_count} />
        <StatCard icon={CalendarOff} label="Non payés" value={summary.unpaid_count} />
      </div>
    </div>
  );
}
