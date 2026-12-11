import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { PaymentStatusBadge } from "@/features/finance/components/payment-status-badge";
import { PAYMENT_METHOD_LABELS } from "@/features/finance/lib/finance-format";
import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";

import { formatDateFr, formatPriceFr, NOT_RECORDED_FR } from "../lib/subscription-payment-report-format";
import type { PaymentReportRow } from "../types/subscription-payment-report";

const HEADER_LABELS = [
  "Date",
  "Enfant",
  "N° inscription",
  "Classe",
  "Formule",
  "Type de journée",
  "Montant attendu",
  "Montant payé (transaction)",
  "Reste",
  "Statut paiement",
  "Mode de paiement",
  "Note",
];

/**
 * Detail table for the Payment Report — one row per
 * `financial_transactions` row (never a double-counted aggregate).
 * "Montant payé" is explicitly labeled "(transaction)" — this one
 * payment's own amount, not the subscription's cumulative total (see
 * `models/subscription_payment_report.rs`'s own doc comment on
 * `PaymentReportRow`). "Montant attendu"/"Reste"/"Statut paiement"
 * reflect the linked subscription's *current* state, shown for
 * context on every row for that subscription — intentionally repeated
 * across multiple rows when a subscription had multiple payments,
 * never implying each row caused the full remaining balance.
 */
export function PaymentReportTable({ data }: { data: PaymentReportRow[] }) {
  return (
    <div className="overflow-auto rounded-md border border-border">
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
              <TableCell className="font-medium text-foreground">
                {row.child_first_name} {row.child_last_name}
              </TableCell>
              <TableCell>{row.registration_number}</TableCell>
              <TableCell>{row.class_name ?? "—"}</TableCell>
              <TableCell>{row.plan_title}</TableCell>
              <TableCell>{DAY_TYPE_LABELS[row.day_type]}</TableCell>
              <TableCell>{row.expected_amount !== null ? formatPriceFr(row.expected_amount) : NOT_RECORDED_FR}</TableCell>
              <TableCell className="font-medium text-foreground">{formatPriceFr(row.transaction_amount)}</TableCell>
              <TableCell>{row.remaining_amount !== null ? formatPriceFr(row.remaining_amount) : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.payment_status ? <PaymentStatusBadge status={row.payment_status} /> : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.payment_method ? PAYMENT_METHOD_LABELS[row.payment_method] : NOT_RECORDED_FR}</TableCell>
              <TableCell className="max-w-48 truncate text-muted-foreground" title={row.notes ?? undefined}>
                {row.notes ?? "—"}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

export function PaymentReportTableSkeleton({ rows = 8 }: { rows?: number }) {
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
