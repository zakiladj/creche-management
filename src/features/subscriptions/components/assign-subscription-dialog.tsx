import { useMemo, useState } from "react";
import { CalendarPlus, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { PaymentStatusBadge } from "@/features/finance/components/payment-status-badge";
import { PAYMENT_METHOD_LABELS } from "@/features/finance/lib/finance-format";
import type { PaymentMethod } from "@/features/finance/types/finance";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { useAssignSubscriptionToChild } from "../hooks/use-assign-subscription-to-child";
import { useSubscriptionPlansForSelection } from "../hooks/use-subscription-plans-for-selection";
import { addDaysToIsoDate, formatDateFr, formatPriceFr, todayIsoDate } from "../lib/subscription-format";
import type { ChildSubscription, PaymentStatus, SubscriptionApiError, SubscriptionPlan } from "../types/subscription";

const CURRENT_YEAR = new Date().getFullYear();
const PAYMENT_METHODS: PaymentMethod[] = ["CASH", "BANK_TRANSFER", "CARD", "OTHER"];

/**
 * Derived directly from the caught error, not from the hook's `error`
 * state — that state update lands on the *next* render, so reading it
 * synchronously right after the `await` rejects would still see the
 * stale (pre-attempt) value.
 */
function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'assigner cet abonnement.";
}

/**
 * `price` alone for a renewal; `price + registration_fee + books_fee`
 * for a child's first subscription ever (Phase 16.4) — never stored,
 * recomputed live as the user picks a plan. `hasPreviousSubscription`
 * is backend-resolved by the caller (never decided in this
 * component), mirroring `pdf_service::resolve_applicable_fees` on the
 * Rust side so this preview and the eventual printed receipt agree.
 */
function planTotal(plan: SubscriptionPlan, hasPreviousSubscription: boolean): number {
  const applicableRegistrationFee = hasPreviousSubscription ? 0 : plan.registration_fee ?? 0;
  const applicableBooksFee = hasPreviousSubscription ? 0 : plan.books_fee ?? 0;
  return plan.price + applicableRegistrationFee + applicableBooksFee;
}

/**
 * A client-side preview of the same 3-tier rule the backend computes
 * for real once the payment is registered (Phase 10.7.1) — never sent
 * as input, purely so the user sees "🟠 Paiement partiel"/"🟢 Payé"
 * before saving.
 */
function previewPaymentStatus(paidNow: number | null, total: number | null): PaymentStatus {
  if (paidNow === null || total === null || paidNow <= 0) return "UNPAID";
  if (paidNow >= total) return "PAID";
  return "PARTIAL";
}

interface AssignSubscriptionDialogProps {
  childId: number;
  triggerLabel: string;
  triggerVariant?: "outline" | "default";
  dialogTitle?: string;
  dialogDescription?: string;
  /** Pre-selects a plan (Phase 10.4.1's renewal flow: default to the same plan the child is renewing). */
  defaultSubscriptionId?: number;
  /** Pre-fills the start date (Phase 10.4.1's renewal flow: defaults to the day after the expiring subscription's own `end_date`). */
  defaultStartDate?: string;
  /**
   * Whether this child has any prior subscription history at all
   * (Phase 16.4) — resolved by the caller from already-fetched,
   * backend-returned data (never decided in this component), gating
   * whether "Frais d'inscription"/"Frais de livres" are added to the
   * computed total. `RenewSubscriptionDialog` always passes `true`
   * (renewing an expiring subscription is itself proof prior history
   * exists); `ChildSubscriptionSection`'s own direct "Ajouter un
   * abonnement" usage passes `history.length > 0`.
   */
  hasPreviousSubscription: boolean;
  /** Called once the child has been assigned, so the caller can close the dialog and refresh the child (rule 54). */
  onAssigned: (subscription: ChildSubscription) => void;
}

/**
 * "Ajouter un abonnement" action on the Child Detail page (Phase 10.4,
 * extended in Phase 10.4.1 with a discount/total breakdown, and in
 * Phase 10.7.1 with the payment itself): choose a plan, choose a start
 * date, the end date and fee breakdown (price/registration fee/books
 * fee/duration) are shown automatically, an optional "Remise"
 * (discount) computes "Total"/"Total à payer", then "Montant payé" —
 * pre-filled with the full "Total à payer" (pay in full by default),
 * editable down only for an installment — with a live "Reste à
 * payer"/payment-status preview, then Save. `assignSubscriptionToChild`
 * now sends both `amount_paid` (the total) and `paid_now` (this new
 * field); the backend registers that initial payment atomically,
 * reusing `register_subscription_payment` wholesale (never a
 * duplicated payment code path). `RenewSubscriptionDialog` reuses this
 * exact component with `defaultSubscriptionId`/`defaultStartDate`
 * pre-filled — a renewal is structurally the same operation (a
 * brand-new `child_subscriptions` row via
 * `assign_subscription_to_child`), never an update of the previous
 * one, so it inherits the same payment capability for free.
 */
export function AssignSubscriptionDialog({
  childId,
  triggerLabel,
  triggerVariant = "outline",
  dialogTitle = "Ajouter un abonnement",
  dialogDescription = "Choisissez la formule d'abonnement et la date de début. La date de fin et le total sont calculés automatiquement.",
  defaultSubscriptionId,
  defaultStartDate,
  hasPreviousSubscription,
  onAssigned,
}: AssignSubscriptionDialogProps) {
  const [open, setOpen] = useState(false);
  const [subscriptionId, setSubscriptionId] = useState(defaultSubscriptionId ? String(defaultSubscriptionId) : "");
  const [startDate, setStartDate] = useState(defaultStartDate ?? todayIsoDate());
  const [discount, setDiscount] = useState("");
  /** `null` until the user first edits it — while `null`, the displayed value always tracks `totalFinal` (rule: "pay in full by default", Phase 10.7.1). */
  const [paidAmountOverride, setPaidAmountOverride] = useState<string | null>(null);
  /** Same default as "Compléter le paiement" — and only CASH reaches the cash register. */
  const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>("CASH");

  const { plans, loading: plansLoading, error: plansError } = useSubscriptionPlansForSelection();
  const { assignSubscriptionToChild, loading: assigning } = useAssignSubscriptionToChild();

  const selectedPlan = useMemo(
    () => plans.find((plan) => String(plan.id) === subscriptionId),
    [plans, subscriptionId],
  );

  const endDatePreview = useMemo(
    () => (selectedPlan && startDate ? addDaysToIsoDate(startDate, selectedPlan.duration_days) : null),
    [selectedPlan, startDate],
  );

  const total = selectedPlan ? planTotal(selectedPlan, hasPreviousSubscription) : null;
  const discountAmount = discount.trim() ? Number(discount) : 0;
  const totalFinal = total !== null ? Math.max(total - discountAmount, 0) : null;
  const discountExceedsTotal = total !== null && discountAmount > total;

  const paidAmountText = paidAmountOverride ?? (totalFinal !== null ? String(totalFinal) : "");
  const paidAmountNumber = paidAmountText.trim() !== "" ? Number(paidAmountText) : null;
  const isPaidAmountValid =
    totalFinal !== null &&
    paidAmountNumber !== null &&
    Number.isFinite(paidAmountNumber) &&
    paidAmountNumber >= 0 &&
    paidAmountNumber <= totalFinal;
  const paidAmountExceedsTotal = totalFinal !== null && paidAmountNumber !== null && paidAmountNumber > totalFinal;
  const remainingPreview = totalFinal !== null && paidAmountNumber !== null ? Math.max(totalFinal - paidAmountNumber, 0) : null;
  const statusPreview = previewPaymentStatus(paidAmountNumber, totalFinal);

  function resetForm() {
    setSubscriptionId(defaultSubscriptionId ? String(defaultSubscriptionId) : "");
    setStartDate(defaultStartDate ?? todayIsoDate());
    setDiscount("");
    setPaidAmountOverride(null);
    setPaymentMethod("CASH");
  }

  function handleOpenChange(nextOpen: boolean) {
    setOpen(nextOpen);
    if (!nextOpen) resetForm();
  }

  async function handleSave() {
    if (!subscriptionId || !startDate || totalFinal === null || discountExceedsTotal || !isPaidAmountValid) return;

    try {
      const subscription = await assignSubscriptionToChild({
        child_id: childId,
        subscription_id: Number(subscriptionId),
        start_date: startDate,
        amount_paid: totalFinal,
        paid_now: paidAmountNumber ?? undefined,
        payment_method: paidAmountNumber !== null && paidAmountNumber > 0 ? paymentMethod : undefined,
      });
      resetForm();
      setOpen(false);
      onAssigned(subscription);
    } catch (err) {
      console.error("[subscriptions] assign_subscription_to_child_command failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger render={<Button variant={triggerVariant} size="sm" />}>
        <CalendarPlus className="size-3.5" />
        {triggerLabel}
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{dialogTitle}</DialogTitle>
          <DialogDescription>{dialogDescription}</DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="assign-subscription-plan">Formule d'abonnement</Label>
            <Select value={subscriptionId} onValueChange={(value) => setSubscriptionId(value ?? "")}>
              <SelectTrigger id="assign-subscription-plan" className="w-full" disabled={plansLoading}>
                <SelectValue placeholder={plansLoading ? "Chargement..." : "Sélectionner..."}>
                  {(raw: string) => {
                    const plan = plans.find((candidate) => String(candidate.id) === raw);
                    return plan ? `${plan.title} — ${formatPriceFr(plan.price)}` : "Sélectionner...";
                  }}
                </SelectValue>
              </SelectTrigger>
              <SelectContent>
                {plans.map((plan) => (
                  <SelectItem key={plan.id} value={String(plan.id)}>
                    {plan.title} — {formatPriceFr(plan.price)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            {plansError ? (
              <p className="text-xs text-muted-foreground">Impossible de charger la liste des abonnements.</p>
            ) : !plansLoading && plans.length === 0 ? (
              <p className="text-xs text-muted-foreground">Aucun abonnement disponible.</p>
            ) : null}
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="assign-subscription-start-day">Date début</Label>
            <FrenchDateSelect
              idPrefix="assign-subscription-start"
              value={startDate}
              onChange={setStartDate}
              minYear={CURRENT_YEAR - 1}
              maxYear={CURRENT_YEAR + 2}
            />
          </div>

          {selectedPlan ? (
            <div className="flex flex-col gap-3 rounded-md border border-border p-3">
              <div className="grid grid-cols-2 gap-3">
                <div className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-muted-foreground">Prix</span>
                  <span className="text-sm text-foreground">{formatPriceFr(selectedPlan.price)}</span>
                </div>
                <div className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-muted-foreground">Frais inscription</span>
                  <span className="text-sm text-foreground">
                    {selectedPlan.registration_fee !== null ? formatPriceFr(selectedPlan.registration_fee) : "—"}
                  </span>
                </div>
                <div className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-muted-foreground">Frais livres</span>
                  <span className="text-sm text-foreground">
                    {selectedPlan.books_fee !== null ? formatPriceFr(selectedPlan.books_fee) : "—"}
                  </span>
                </div>
                <div className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-muted-foreground">Durée</span>
                  <span className="text-sm text-foreground">{selectedPlan.duration_days} jours</span>
                </div>
                {endDatePreview ? (
                  <div className="col-span-2 flex flex-col gap-1">
                    <span className="text-xs font-medium text-muted-foreground">Date fin (calculée automatiquement)</span>
                    <span className="text-sm text-foreground">{formatDateFr(endDatePreview)}</span>
                  </div>
                ) : null}
              </div>

              <div className="flex flex-col gap-1.5">
                <Label htmlFor="assign-subscription-discount">Remise (DA)</Label>
                <Input
                  id="assign-subscription-discount"
                  type="number"
                  min={0}
                  step="0.01"
                  inputMode="decimal"
                  placeholder="Ex. 500"
                  value={discount}
                  onChange={(event) => setDiscount(event.target.value)}
                  aria-invalid={discountExceedsTotal}
                />
                {discountExceedsTotal ? (
                  <p role="alert" className="text-xs text-destructive">
                    La remise ne peut pas dépasser le total ({formatPriceFr(total!)}).
                  </p>
                ) : null}
              </div>

              <div className="flex items-center justify-between border-t border-border pt-2">
                <span className="text-sm text-muted-foreground">Total</span>
                <span className="text-sm text-foreground">{formatPriceFr(total!)}</span>
              </div>
              <div className="flex items-center justify-between">
                <span className="text-sm font-medium text-foreground">Total à payer</span>
                <span className="text-sm font-medium text-foreground">{formatPriceFr(totalFinal!)}</span>
              </div>

              <div className="flex flex-col gap-1.5 border-t border-border pt-2">
                <Label htmlFor="assign-subscription-paid-amount">Montant payé (DA)</Label>
                <Input
                  id="assign-subscription-paid-amount"
                  type="number"
                  min={0}
                  max={totalFinal!}
                  step="0.01"
                  inputMode="decimal"
                  value={paidAmountText}
                  onChange={(event) => setPaidAmountOverride(event.target.value)}
                  aria-invalid={paidAmountExceedsTotal}
                />
                <p className="text-xs text-muted-foreground">
                  Rempli automatiquement avec le total à payer — modifiez-le uniquement si le parent paie en
                  plusieurs fois.
                </p>
                {paidAmountExceedsTotal ? (
                  <p role="alert" className="text-xs text-destructive">
                    Le montant payé ne peut pas dépasser le total à payer ({formatPriceFr(totalFinal!)}).
                  </p>
                ) : null}
              </div>

              {paidAmountNumber !== null && paidAmountNumber > 0 ? (
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="assign-subscription-payment-method">Mode de paiement</Label>
                  <Select value={paymentMethod} onValueChange={(value) => setPaymentMethod((value ?? "CASH") as PaymentMethod)}>
                    <SelectTrigger id="assign-subscription-payment-method" className="w-full">
                      <SelectValue>{(value: PaymentMethod) => PAYMENT_METHOD_LABELS[value]}</SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {PAYMENT_METHODS.map((method) => (
                        <SelectItem key={method} value={method}>
                          {PAYMENT_METHOD_LABELS[method]}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
              ) : null}

              <div className="flex items-center justify-between">
                <span className="text-sm text-muted-foreground">Reste à payer</span>
                <span className="text-sm text-foreground">
                  {remainingPreview !== null ? formatPriceFr(remainingPreview) : "—"}
                </span>
              </div>
              <div className="flex items-center justify-between">
                <span className="text-sm text-muted-foreground">Statut</span>
                <PaymentStatusBadge status={statusPreview} />
              </div>
            </div>
          ) : null}
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={assigning}>
            Annuler
          </Button>
          <Button
            onClick={() => void handleSave()}
            disabled={assigning || !subscriptionId || !startDate || discountExceedsTotal || !isPaidAmountValid}
          >
            {assigning ? <Loader2 className="size-3.5 animate-spin" /> : <CalendarPlus className="size-3.5" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
