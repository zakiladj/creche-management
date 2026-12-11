import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { PAYMENT_METHOD_LABELS, SOURCE_TYPE_LABELS, TRANSACTION_TYPE_LABELS, formatDateFr, formatPriceFr } from "../lib/finance-format";
import type { FinancialTransactionRow } from "../types/finance";

const HEADER_LABELS = ["Date", "Type", "Catégorie", "Montant", "Source", "Notes"];

/** Formats the "Source" column: the child's name when resolvable (subscription payments), otherwise the source type's own French label plus its raw id, if any. */
function sourceLabel(row: FinancialTransactionRow): string {
  if (row.source_child_first_name && row.source_child_last_name) {
    return `${row.source_child_first_name} ${row.source_child_last_name}`;
  }
  return row.source_id !== null ? `${SOURCE_TYPE_LABELS[row.source_type]} #${row.source_id}` : SOURCE_TYPE_LABELS[row.source_type];
}

export function FinancialTransactionsTable({ data }: { data: FinancialTransactionRow[] }) {
  return (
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
          <TableRow key={row.id}>
            <TableCell>{formatDateFr(row.entry_date)}</TableCell>
            <TableCell>
              <Badge variant={row.transaction_type === "REVENUE" ? "success" : "destructive"}>
                {TRANSACTION_TYPE_LABELS[row.transaction_type]}
              </Badge>
            </TableCell>
            <TableCell>{row.category_name ?? "—"}</TableCell>
            <TableCell className="font-medium text-foreground">{formatPriceFr(row.amount)}</TableCell>
            <TableCell>{sourceLabel(row)}</TableCell>
            <TableCell className="max-w-64 truncate text-muted-foreground" title={row.notes ?? undefined}>
              {row.payment_method ? `${PAYMENT_METHOD_LABELS[row.payment_method]}${row.notes ? " — " : ""}` : ""}
              {row.notes ?? (row.payment_method ? "" : "—")}
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

export function FinancialTransactionsTableSkeleton({ rows = 8 }: { rows?: number }) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          {HEADER_LABELS.map((label) => (
            <TableHead key={label}>{label}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {Array.from({ length: rows }, (_, rowIndex) => (
          <TableRow key={rowIndex}>
            {HEADER_LABELS.map((label) => (
              <TableCell key={label}>
                <Skeleton className="h-4 w-full max-w-24" />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
