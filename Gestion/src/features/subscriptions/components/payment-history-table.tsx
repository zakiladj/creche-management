import type { ReactNode } from "react";
import { useState } from "react";

import { PAYMENT_METHOD_LABELS } from "@/features/finance/lib/finance-format";
import type { FinancialTransactionRow } from "@/features/finance/types/finance";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { formatDateFr, formatPriceFr } from "../lib/subscription-format";

const HEADER_LABELS = ["Date", "Montant", "Méthode", "Type"];

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface PaymentHistoryTableProps {
  payments: FinancialTransactionRow[];
}

/**
 * "Historique des paiements" table (Phase 10.7.2) — every
 * `financial_transactions` row already fetched for one subscription
 * (`useSubscriptionPaymentHistory`), never a second payment record.
 * "Type" reuses each transaction's own auto-generated `notes` ("Paiement
 * complet"/"Paiement partiel de l'abonnement enfant", set once by
 * `financial_transaction_service::register_subscription_payment` in
 * Phase 10.7) rather than inventing a new stored "payment type" field —
 * the data this phase's own UI mock wants ("Paiement initial") already
 * exists, just under a different name. Clicking a row opens a detail
 * dialog (Date/Amount/Payment method/Category/Related child/Related
 * subscription/Notes/who registered it) — every field already present
 * on the same already-fetched row, no second fetch needed.
 */
export function PaymentHistoryTable({ payments }: PaymentHistoryTableProps) {
  const [selected, setSelected] = useState<FinancialTransactionRow | null>(null);

  return (
    <>
      <Table>
        <TableHeader>
          <TableRow>
            {HEADER_LABELS.map((label) => (
              <TableHead key={label}>{label}</TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {payments.map((payment) => (
            <TableRow
              key={payment.id}
              className="cursor-pointer hover:bg-muted/50"
              onClick={() => setSelected(payment)}
            >
              <TableCell>{formatDateFr(payment.entry_date)}</TableCell>
              <TableCell className="font-medium text-foreground">{formatPriceFr(payment.amount)}</TableCell>
              <TableCell>{payment.payment_method ? PAYMENT_METHOD_LABELS[payment.payment_method] : "—"}</TableCell>
              <TableCell className="text-muted-foreground">{payment.notes ?? "—"}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>

      <Dialog
        open={selected !== null}
        onOpenChange={(open) => {
          if (!open) setSelected(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Détail du paiement</DialogTitle>
            <DialogDescription>Paiement n° {selected?.id}</DialogDescription>
          </DialogHeader>

          {selected ? (
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <DetailField label="Date" value={formatDateFr(selected.entry_date)} />
              <DetailField label="Montant" value={formatPriceFr(selected.amount)} />
              <DetailField
                label="Méthode de paiement"
                value={selected.payment_method ? PAYMENT_METHOD_LABELS[selected.payment_method] : "—"}
              />
              <DetailField label="Catégorie" value={selected.category_name ?? "—"} />
              <DetailField
                label="Enfant concerné"
                value={
                  selected.source_child_first_name && selected.source_child_last_name
                    ? `${selected.source_child_first_name} ${selected.source_child_last_name}`
                    : "—"
                }
              />
              <DetailField
                label="Abonnement concerné"
                value={selected.source_id !== null ? `Abonnement n° ${selected.source_id}` : "—"}
              />
              <DetailField label="Enregistré par" value={selected.created_by ?? "—"} />
              <div className="col-span-1 sm:col-span-2">
                <DetailField label="Notes" value={selected.notes ?? "—"} />
              </div>
            </div>
          ) : null}

          <DialogFooter>
            <Button variant="outline" onClick={() => setSelected(null)}>
              Fermer
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </>
  );
}

export function PaymentHistoryTableSkeleton({ rows = 3 }: { rows?: number }) {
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
