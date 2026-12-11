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
import { DAY_TYPE_LABELS } from "@/features/subscriptions/lib/subscription-format";

import { formatDateFr, formatPriceFr, NOT_RECORDED_FR, SUBSCRIPTION_STATUS_LABELS } from "../lib/subscription-payment-report-format";
import type { SubscriptionReportRow } from "../types/subscription-payment-report";

const HEADER_LABELS = [
  "Enfant",
  "N° inscription",
  "Classe",
  "Formule",
  "Type de journée",
  "Date de début",
  "Date de fin",
  "Montant attendu",
  "Statut abonnement",
  "Statut paiement",
  "Montant payé",
  "Reste à payer",
];

/**
 * Detail table for the Subscription Report — exactly the columns this
 * phase's own spec named. Read-only: no row action can mutate a
 * subscription. `class_id`/`class_name` are always the child's
 * *current* class (see `models/subscription_payment_report.rs`'s own
 * documented limitation — `child_subscriptions` has no historical
 * class column).
 */
export function SubscriptionReportTable({ data }: { data: SubscriptionReportRow[] }) {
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
            <TableRow key={row.child_subscription_id}>
              <TableCell className="font-medium text-foreground">
                {row.child_first_name} {row.child_last_name}
              </TableCell>
              <TableCell>{row.registration_number}</TableCell>
              <TableCell>{row.class_name ?? "—"}</TableCell>
              <TableCell>{row.plan_title}</TableCell>
              <TableCell>{DAY_TYPE_LABELS[row.day_type]}</TableCell>
              <TableCell>{formatDateFr(row.start_date)}</TableCell>
              <TableCell>{formatDateFr(row.end_date)}</TableCell>
              <TableCell>{row.expected_amount !== null ? formatPriceFr(row.expected_amount) : NOT_RECORDED_FR}</TableCell>
              <TableCell>{SUBSCRIPTION_STATUS_LABELS[row.subscription_status]}</TableCell>
              <TableCell>{row.payment_status ? <PaymentStatusBadge status={row.payment_status} /> : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.paid_amount !== null ? formatPriceFr(row.paid_amount) : NOT_RECORDED_FR}</TableCell>
              <TableCell>{row.remaining_amount !== null ? formatPriceFr(row.remaining_amount) : NOT_RECORDED_FR}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

export function SubscriptionReportTableSkeleton({ rows = 8 }: { rows?: number }) {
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
