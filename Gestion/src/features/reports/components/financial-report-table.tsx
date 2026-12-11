import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { PAYMENT_METHOD_LABELS, SOURCE_TYPE_LABELS, TRANSACTION_TYPE_LABELS } from "@/features/finance/lib/finance-format";

import { formatDateFr, formatPriceFr, NOT_RECORDED_FR } from "../lib/subscription-payment-report-format";
import type { FinancialReportRow } from "../types/financial-report";

const HEADER_LABELS = ["Date", "Type", "Catégorie", "Montant", "Mode de paiement", "Enfant", "Abonnement", "Classe", "Source", "Note"];

/**
 * Detail table for the Finances report — exactly the columns this
 * phase's own spec named. Read-only: no row action can mutate a
 * transaction. `child`/`plan`/`class` columns show "Non renseigné"
 * for any row that isn't `source_type = 'CHILD_SUBSCRIPTION'` (an
 * `EMPLOYEE_PAYMENT`/`OTHER` row, e.g. a manually-logged expense) —
 * never a fabricated child/subscription.
 */
export function FinancialReportTable({ data }: { data: FinancialReportRow[] }) {
  return (
    <div className="overflow-x-auto">
      <Table>
        <TableHeader>
          <TableRow>
            {HEADER_LABELS.map((label) => (
              <TableHead key={label}>{label}</TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {data.map((row) => (
            <TableRow key={row.transaction_id}>
              <TableCell>{formatDateFr(row.entry_date)}</TableCell>
              <TableCell>{TRANSACTION_TYPE_LABELS[row.transaction_type]}</TableCell>
              <TableCell>{row.category_name ?? NOT_RECORDED_FR}</TableCell>
              <TableCell>{formatPriceFr(row.amount)}</TableCell>
              <TableCell>{row.payment_method ? PAYMENT_METHOD_LABELS[row.payment_method] : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.child_id ? `${row.child_first_name} ${row.child_last_name}` : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.plan_title ?? NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.class_name ?? NOT_RECORDED_FR}</TableCell>
              <TableCell>{SOURCE_TYPE_LABELS[row.source_type]}</TableCell>
              <TableCell className="max-w-48 truncate">{row.notes ?? NOT_RECORDED_FR}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

export function FinancialReportTableSkeleton({ rows }: { rows: number }) {
  return (
    <div className="flex flex-col gap-2">
      {Array.from({ length: rows }).map((_, index) => (
        <Skeleton key={index} className="h-10 w-full" />
      ))}
    </div>
  );
}
