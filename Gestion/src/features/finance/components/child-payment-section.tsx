import type { ReactNode } from "react";

import type { Child } from "@/features/children/types/child";
import { usePermission } from "@/features/auth/hooks/use-permission";
import { useCurrentChildSubscription } from "@/features/subscriptions/hooks/use-current-child-subscription";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { CompletePaymentDialog } from "./complete-payment-dialog";
import { PaymentStatusBadge } from "./payment-status-badge";
import { formatPriceFr } from "../lib/finance-format";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

interface ChildPaymentSectionProps {
  child: Child;
}

/**
 * "Paiement" section of the Child Detail page (Phase 10.7) — a new
 * sibling to "Abonnement" (`ChildSubscriptionSection`), not nested
 * inside it, per this phase's own spec. Reuses the *existing*
 * `useCurrentChildSubscription` hook (Phase 10.4) rather than
 * duplicating the "which subscription is current" logic — this
 * section is purely a payment-progress view over the same
 * subscription that card already shows. `CompletePaymentDialog`'s
 * trigger label is context-sensitive: "Enregistrer un paiement" before
 * anything has ever been paid, "Compléter le paiement" once a partial
 * payment exists (this phase's own literal spec wording), and hidden
 * entirely once `payment_status = PAID` — nothing left to pay.
 */
export function ChildPaymentSection({ child }: ChildPaymentSectionProps) {
  const { manage: canManagePayments } = usePermission("FINANCE");
  const { subscription, loading, reload } = useCurrentChildSubscription(child.id);

  return (
    <Card>
      <CardHeader>
        <CardTitle>Paiement</CardTitle>
      </CardHeader>
      <CardContent>
        {loading ? (
          <Skeleton className="h-4 w-full max-w-64" />
        ) : subscription === null ? (
          <span className="text-sm text-foreground">Aucun abonnement actif</span>
        ) : subscription.amount_paid === null ? (
          <span className="text-sm text-foreground">Aucun montant final enregistré pour cet abonnement</span>
        ) : (
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
              <DetailField label="Total" value={formatPriceFr(subscription.amount_paid)} />
              <DetailField label="Payé" value={formatPriceFr(subscription.paid_amount ?? 0)} />
              <DetailField
                label="Restant"
                value={formatPriceFr(subscription.remaining_amount ?? subscription.amount_paid)}
              />
              <DetailField label="Statut" value={<PaymentStatusBadge status={subscription.payment_status ?? "UNPAID"} />} />
            </div>
            {subscription.payment_status !== "PAID" && canManagePayments ? (
              <CompletePaymentDialog
                childSubscriptionId={subscription.id}
                remainingAmount={subscription.remaining_amount ?? subscription.amount_paid}
                triggerLabel={subscription.payment_status === "PARTIAL" ? "Compléter le paiement" : "Enregistrer un paiement"}
                onPaid={reload}
              />
            ) : null}
          </div>
        )}
      </CardContent>
    </Card>
  );
}
