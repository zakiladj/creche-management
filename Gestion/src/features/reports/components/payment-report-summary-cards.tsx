import { CalendarClock, CircleDollarSign, Clock3, FileCheck, Receipt, Wallet, CalendarOff } from "lucide-react";

import { StatCard } from "@/components/stat-card";

import { formatPriceFr } from "../lib/subscription-payment-report-format";
import type { PaymentReportSummary } from "../types/subscription-payment-report";

/**
 * Stat-card rows for the Payment Report — reuses the existing
 * `StatCard` component (rule 26). "Total attendu"/"Reste à payer"/
 * "Payés"/"Partiellement payés"/"Non payés" are a *current-state*
 * snapshot of the filtered subscriptions (never bound to the selected
 * period); "Total encaissé"/"Nombre de paiements" are the genuinely
 * period-bound cash-flow figures (`financial_transactions.entry_date`).
 * Both halves are labeled distinctly so this difference is never
 * ambiguous to the person reading the report.
 */
export function PaymentReportSummaryCards({ summary }: { summary: PaymentReportSummary }) {
  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
        <StatCard icon={CircleDollarSign} label="Total attendu" value={formatPriceFr(summary.total_expected_amount)} />
        <StatCard icon={CalendarClock} label="Reste à payer" value={formatPriceFr(summary.total_remaining_amount)} />
        <StatCard icon={FileCheck} label="Payés" value={summary.paid_count} />
        <StatCard icon={Clock3} label="Partiellement payés" value={summary.partial_count} />
        <StatCard icon={CalendarOff} label="Non payés" value={summary.unpaid_count} />
      </div>
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
        <StatCard icon={Wallet} label="Total encaissé (période)" value={formatPriceFr(summary.total_collected)} />
        <StatCard icon={Receipt} label="Nombre de paiements (période)" value={summary.transaction_count} />
      </div>
    </div>
  );
}
