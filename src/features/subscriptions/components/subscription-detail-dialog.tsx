import type { ReactNode } from "react";

import { Download, FileText, Loader2 } from "lucide-react";

import type { Child } from "@/features/children/types/child";
import { CompletePaymentDialog } from "@/features/finance/components/complete-payment-dialog";
import { PaymentStatusBadge } from "@/features/finance/components/payment-status-badge";
import { useParent } from "@/features/parents/hooks/use-parent";
import type { ChildParent } from "@/features/parents/types/child-parent";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

import {
  SUBSCRIPTION_TYPE_LABELS,
  childSubscriptionStatusLabel,
  computeSubscriptionFinancials,
  formatDateFr,
  formatPriceFr,
  remainingDays,
} from "../lib/subscription-format";
import type { ChildSubscription, SubscriptionPlan } from "../types/subscription";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

function amountOrDash(value: number | null): string {
  return value !== null ? formatPriceFr(value) : "—";
}

interface SubscriptionDetailDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  child: Child;
  className: string | null;
  childParents: ChildParent[];
  childSubscription: ChildSubscription;
  plan: SubscriptionPlan | undefined;
  onPrintReceipt: () => void;
  onSaveReceipt: () => void;
  printing: boolean;
  /** Called once a payment has been registered from this dialog, so the caller can refresh (rule 54). Phase 10.7.1. */
  onPaid: () => void;
  /**
   * Whether `childSubscription` is this child's first subscription
   * ever, or a renewal (Phase 16.4) — backend-resolved by the caller
   * (never decided here), so "Sous-total"/"Remise" match the printed
   * receipt for the exact same row. `null` while that classification
   * is still loading; the financial figures that depend on it show a
   * loading skeleton instead of a momentarily-wrong number.
   */
  isFirstSubscription: boolean | null;
}

/**
 * "Voir détail" action on the Child Profile's "Abonnement" section
 * (Phase 10.4.2) — a read-only detail view of one `child_subscriptions`
 * row: Child Information, Subscription Information, and Financial
 * Information, per this phase's own spec. Every figure in "Financial
 * Information" comes from `computeSubscriptionFinancials` (this
 * feature's own shared helper, also the basis for the payment receipt
 * PDF) — never recomputed ad hoc here, satisfying "reuse existing
 * subscription calculation logic, do not duplicate business rules."
 *
 * "Parent information if available" resolves the *first* linked
 * `child_parents` row (if any) to a full `Parent` record via the
 * existing `useParent` hook — a cross-feature import already
 * precedented by `child-detail-page.tsx` itself consuming
 * `useChildParents`. Fetched lazily: `useParent` skips the call
 * entirely while no parent is linked (`id: null`).
 *
 * Phase 10.7.1 adds a "Statut de paiement" row and a conditional
 * "Compléter le paiement" button (shown only while `remaining_amount >
 * 0`), reusing the *existing* `CompletePaymentDialog` unchanged — the
 * same dialog `ChildPaymentSection` already uses on the Child Profile.
 */
export function SubscriptionDetailDialog({
  open,
  onOpenChange,
  child,
  className,
  childParents,
  childSubscription,
  plan,
  onPrintReceipt,
  onSaveReceipt,
  printing,
  onPaid,
  isFirstSubscription,
}: SubscriptionDetailDialogProps) {
  const firstParentId = childParents[0]?.parent_id ?? null;
  const { parent } = useParent(firstParentId);

  const financials =
    plan && isFirstSubscription !== null ? computeSubscriptionFinancials(plan, childSubscription, isFirstSubscription) : null;
  const days = remainingDays(childSubscription.end_date);
  const remaining = childSubscription.remaining_amount;
  const needsCompletion = remaining !== null && remaining > 0;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Détail de l'abonnement</DialogTitle>
          <DialogDescription>
            Abonnement n° {childSubscription.id} — {plan?.title ?? "—"}
          </DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-5">
          <div>
            <h4 className="mb-3 text-sm font-semibold text-foreground">Informations de l'enfant</h4>
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <DetailField label="ID enfant" value={child.id} />
              <DetailField label="Prénom" value={child.first_name} />
              <DetailField label="Nom" value={child.last_name} />
              <DetailField label="Classe" value={className ?? "—"} />
              <DetailField label="Parent" value={parent ? `${parent.first_name} ${parent.last_name}` : "—"} />
              <DetailField label="Téléphone du parent" value={parent?.phone ?? "—"} />
            </div>
          </div>

          <div>
            <h4 className="mb-3 text-sm font-semibold text-foreground">Informations de l'abonnement</h4>
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <DetailField label="ID abonnement" value={childSubscription.id} />
              <DetailField label="Formule" value={plan ? `${plan.title} (${SUBSCRIPTION_TYPE_LABELS[plan.subscription_type]})` : "—"} />
              <DetailField label="Date début" value={formatDateFr(childSubscription.start_date)} />
              <DetailField label="Date fin" value={formatDateFr(childSubscription.end_date)} />
              <DetailField label="Durée" value={plan ? `${plan.duration_days} jours` : "—"} />
              <DetailField label="Statut" value={childSubscriptionStatusLabel(childSubscription)} />
              <DetailField
                label="Jours restants"
                value={days >= 0 ? `${days} jour${days > 1 ? "s" : ""}` : `Expiré depuis ${Math.abs(days)} jour${Math.abs(days) > 1 ? "s" : ""}`}
              />
            </div>
          </div>

          <div>
            <h4 className="mb-3 text-sm font-semibold text-foreground">Informations financières</h4>
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <DetailField label="Prix de l'abonnement" value={plan ? formatPriceFr(plan.price) : "—"} />
              <DetailField
                label="Frais d'inscription"
                value={plan?.registration_fee !== null && plan?.registration_fee !== undefined ? formatPriceFr(plan.registration_fee) : "—"}
              />
              <DetailField
                label="Frais de livres"
                value={plan?.books_fee !== null && plan?.books_fee !== undefined ? formatPriceFr(plan.books_fee) : "—"}
              />
              <DetailField label="Sous-total" value={financials ? formatPriceFr(financials.subtotal) : "—"} />
              <DetailField label="Remise" value={financials ? amountOrDash(financials.discount) : "—"} />
              <DetailField label="Montant final" value={financials ? amountOrDash(financials.finalAmount) : "—"} />
              <DetailField label="Montant payé" value={financials ? amountOrDash(financials.amountPaid) : "—"} />
              <DetailField label="Reste à payer" value={financials ? amountOrDash(financials.remainingAmount) : "—"} />
              <DetailField
                label="Statut de paiement"
                value={
                  childSubscription.payment_status ? (
                    <PaymentStatusBadge status={childSubscription.payment_status} />
                  ) : (
                    "—"
                  )
                }
              />
            </div>
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Fermer
          </Button>
          <Button variant="outline" disabled={printing} onClick={onSaveReceipt} aria-label="Télécharger le reçu">
            {printing ? <Loader2 className="size-3.5 animate-spin" /> : <Download className="size-3.5" />}
            Télécharger
          </Button>
          <Button disabled={printing} onClick={onPrintReceipt}>
            {printing ? <Loader2 className="size-3.5 animate-spin" /> : <FileText className="size-3.5" />}
            Imprimer reçu
          </Button>
          {needsCompletion ? (
            <CompletePaymentDialog
              childSubscriptionId={childSubscription.id}
              remainingAmount={remaining!}
              triggerLabel="Compléter le paiement"
              onPaid={onPaid}
            />
          ) : null}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
