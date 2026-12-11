import { CircleDollarSign, Receipt, TrendingDown, TrendingUp, Wallet } from "lucide-react";

import { StatCard } from "@/components/stat-card";

import { formatPriceFr } from "../lib/subscription-payment-report-format";
import type { FinancialReportSummary } from "../types/financial-report";

/**
 * Stat-card row for the Finances report (labelled Revenus / Charges /
 * Résultat net since Phase 18; Résultat net = Revenus − Charges, exact,
 * computed backend-side and never clamped — it may be negative) — reuses the existing
 * `StatCard` component (rule 26). Every figure here is period-bound
 * (scoped by the request's own `date_from`/`date_to`, via
 * `financial_transactions.entry_date`) — unlike Phase 12.2's
 * Subscription Report, this report has only one kind of total, so
 * there is no "current snapshot vs. period" split to label separately.
 */
export function FinancialReportSummaryCards({ summary }: { summary: FinancialReportSummary }) {
  return (
    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
      <StatCard icon={TrendingUp} label="Revenus" value={formatPriceFr(summary.total_revenue)} />
      <StatCard icon={TrendingDown} label="Charges" value={formatPriceFr(summary.total_expenses)} />
      <StatCard icon={Wallet} label="Résultat net" value={formatPriceFr(summary.net_balance)} />
      <StatCard icon={CircleDollarSign} label="Nombre de transactions" value={summary.total_transaction_count} />
      <StatCard icon={Receipt} label="Recettes / Dépenses" value={`${summary.revenue_transaction_count} / ${summary.expense_transaction_count}`} />
    </div>
  );
}
