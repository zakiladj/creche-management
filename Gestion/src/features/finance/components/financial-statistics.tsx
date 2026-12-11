import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { formatPriceFr } from "../lib/finance-format";
import type { FinancialStatistics as FinancialStatisticsData, PeriodFinancialStats } from "../types/finance";

function PeriodCard({ title, stats }: { title: string; stats: PeriodFinancialStats }) {
  return (
    <Card size="sm">
      <CardHeader>
        <CardTitle className="text-sm">{title}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between text-sm">
          <span className="text-muted-foreground">Revenus</span>
          <span className="font-medium text-success">{formatPriceFr(stats.revenue)}</span>
        </div>
        <div className="flex items-center justify-between text-sm">
          <span className="text-muted-foreground">Dépenses</span>
          <span className="font-medium text-destructive">{formatPriceFr(stats.expenses)}</span>
        </div>
        <div className="flex items-center justify-between border-t border-border pt-1.5 text-sm">
          <span className="font-medium text-foreground">Solde</span>
          <span className="font-semibold text-foreground">{formatPriceFr(stats.balance)}</span>
        </div>
      </CardContent>
    </Card>
  );
}

interface FinancialStatisticsProps {
  statistics: FinancialStatisticsData | null;
  loading: boolean;
}

/** Daily/Weekly/Monthly Revenue/Expenses/Balance statistics header for the Financial Transactions page (Phase 10.7). */
export function FinancialStatistics({ statistics, loading }: FinancialStatisticsProps) {
  if (loading || statistics === null) {
    return (
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
        {Array.from({ length: 3 }, (_, index) => (
          <Skeleton key={index} className="h-[130px] w-full" />
        ))}
      </div>
    );
  }

  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
      <PeriodCard title="Aujourd'hui" stats={statistics.today} />
      <PeriodCard title="Cette semaine" stats={statistics.this_week} />
      <PeriodCard title="Ce mois" stats={statistics.this_month} />
    </div>
  );
}
