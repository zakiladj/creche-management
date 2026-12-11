import { PiggyBank } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { formatPriceFr } from "@/features/finance/lib/finance-format";
import type { ExpenseCategoryBucket } from "@/features/finance/types/expense";

import { NOT_RECORDED_FR } from "../lib/subscription-payment-report-format";

interface ExpenseBreakdownCardProps {
  buckets: ExpenseCategoryBucket[] | null;
  loading: boolean;
  error: string | null;
  onRetry: () => void;
  /** `false` when an active filter (class, plan, child, payment method, revenue-only type) can never match a charge. */
  applicable: boolean;
}

/** "Charges par catégorie" — a compact exact table (category, count, amount, share) rather than a chart: a handful of rows, no extra canvas. */
export function ExpenseBreakdownCard({ buckets, loading, error, onRetry, applicable }: ExpenseBreakdownCardProps) {
  const total = buckets?.reduce((sum, bucket) => sum + bucket.total_amount, 0) ?? 0;

  return (
    <Card className="lg:col-span-2">
      <CardContent>
        <h3 className="mb-3 text-sm font-medium text-foreground">Charges par catégorie</h3>
        {!applicable ? (
          <p className="text-sm text-muted-foreground">Non applicable avec les filtres actuels (les charges ne sont liées ni à une classe, ni à un enfant, ni à un mode de paiement).</p>
        ) : error ? (
          <ErrorState title="Impossible de charger les charges." description={error} onRetry={onRetry} />
        ) : loading || !buckets ? (
          <Skeleton className="h-24 w-full" />
        ) : buckets.length === 0 ? (
          <EmptyState icon={PiggyBank} title="Aucune charge" description="Aucune charge enregistrée sur cette période." />
        ) : (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Catégorie</TableHead>
                <TableHead>Charges</TableHead>
                <TableHead>Montant</TableHead>
                <TableHead>Part</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {buckets.map((bucket) => (
                <TableRow key={bucket.category_id ?? "none"}>
                  <TableCell className="font-medium text-foreground">{bucket.category_name ?? NOT_RECORDED_FR}</TableCell>
                  <TableCell>{bucket.expense_count}</TableCell>
                  <TableCell className="font-medium text-foreground">{formatPriceFr(bucket.total_amount)}</TableCell>
                  <TableCell>{total > 0 ? `${Math.round((bucket.total_amount / total) * 100)} %` : "—"}</TableCell>
                </TableRow>
              ))}
              <TableRow>
                <TableCell className="font-semibold text-foreground">Total</TableCell>
                <TableCell>{buckets.reduce((sum, bucket) => sum + bucket.expense_count, 0)}</TableCell>
                <TableCell className="font-semibold text-foreground">{formatPriceFr(total)}</TableCell>
                <TableCell />
              </TableRow>
            </TableBody>
          </Table>
        )}
      </CardContent>
    </Card>
  );
}
