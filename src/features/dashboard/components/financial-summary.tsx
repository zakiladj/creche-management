import { Banknote, Landmark, Wallet } from "lucide-react";
import { Link } from "react-router";

import { formatPriceFr } from "@/features/finance/lib/finance-format";
import type { DashboardWidget } from "../hooks/use-dashboard-widget";
import type { DashboardFinance } from "../types/dashboard-overview";
import { DashboardWidgetCard } from "./dashboard-widget-card";

const MONTHS = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

function periodLabel(start: string): string {
  const [year, month] = start.split("-").map(Number);
  return `${MONTHS[month - 1]} ${year}`;
}

/**
 * Month-to-date figures straight from the authoritative report/cash
 * services. "Encaissements" is all revenue recorded in the month (any
 * payment method); "Solde de caisse" is physical cash only — the two are
 * different dimensions and are labelled as such (rules 199–201).
 */
export function FinancialSummary({ widget }: { widget: DashboardWidget<DashboardFinance> }) {
  const data = widget.data;
  return (
    <DashboardWidgetCard
      title={data ? `Résumé financier — ${periodLabel(data.period_start)}` : "Résumé financier"}
      icon={Wallet}
      accent="green"
      status={widget.status}
      onRetry={widget.reload}
      skeletonHeight={150}
      restrictedMessage="Votre compte n'a pas accès au module Finance."
    >
      {data && (
        <div className="flex flex-col gap-3">
          <dl className="grid grid-cols-3 gap-2">
            <Figure label="Encaissements" value={formatPriceFr(data.collected)} accent="green" />
            <Figure label="Charges" value={formatPriceFr(data.expenses)} accent="amber" />
            <Figure label="Résultat net" value={formatPriceFr(data.net_result)} accent={data.net_result >= 0 ? "blue" : "red"} />
          </dl>
          <Link to="/finance/cash" data-accent="teal" className="dash-interactive flex items-center justify-between gap-3 rounded-lg border p-2.5">
            <span className="flex items-center gap-2 text-sm">
              <span className="dash-accent-icon flex size-8 items-center justify-center rounded-md"><Landmark className="size-4" aria-hidden /></span>
              <span className="flex flex-col">
                <span className="text-xs text-muted-foreground">Solde de caisse (espèces)</span>
                <span className="font-semibold tabular-nums text-foreground">
                  {data.open_cash_session ? formatPriceFr(data.open_cash_session.theoretical_balance) : "Aucune caisse ouverte"}
                </span>
              </span>
            </span>
            <span className="text-xs font-medium text-primary">Ouvrir la caisse</span>
          </Link>
          <Link to="/finance/transactions" data-accent="amber" className="dash-interactive flex items-center justify-between gap-3 rounded-lg border p-2.5">
            <span className="flex items-center gap-2 text-sm">
              <span className="dash-accent-icon flex size-8 items-center justify-center rounded-md"><Banknote className="size-4" aria-hidden /></span>
              <span className="flex flex-col">
                <span className="text-xs text-muted-foreground">Abonnements à surveiller</span>
                <span className="font-semibold text-foreground">
                  {data.pending_payments_count === 0
                    ? "Aucun paiement en attente"
                    : `${data.pending_payments_count} en attente · ${formatPriceFr(data.pending_payments_amount)} restant`}
                </span>
              </span>
            </span>
            <span className="text-xs font-medium text-primary">Voir les paiements</span>
          </Link>
        </div>
      )}
    </DashboardWidgetCard>
  );
}

function Figure({ label, value, accent }: { label: string; value: string; accent: string }) {
  return (
    <div data-accent={accent} className="flex flex-col gap-0.5 rounded-lg border p-2.5">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="dash-accent-text truncate text-base font-semibold tabular-nums" title={value}>{value}</dd>
    </div>
  );
}
