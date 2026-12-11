import { useState } from "react";
import { CircleDollarSign, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { FrenchDateSelect } from "@/components/shared/french-date-select";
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

import { useRegisterSubscriptionPayment } from "../hooks/use-register-subscription-payment";
import { PAYMENT_METHOD_LABELS } from "../lib/finance-format";
import { formatPriceFr, todayIsoDate } from "../lib/finance-format";
import type { FinanceApiError, PaymentMethod, SubscriptionPaymentResult } from "../types/finance";

const CURRENT_YEAR = new Date().getFullYear();
const PAYMENT_METHODS: PaymentMethod[] = ["CASH", "BANK_TRANSFER", "CARD", "OTHER"];

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<FinanceApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'enregistrer ce paiement.";
}

interface CompletePaymentDialogProps {
  childSubscriptionId: number;
  remainingAmount: number;
  triggerLabel: string;
  /** Called once the payment has been recorded, so the caller can refresh the subscription/statistics (rule 54). */
  onPaid: (result: SubscriptionPaymentResult) => void;
}

/**
 * "Compléter le paiement" / "Enregistrer un paiement" action (Phase
 * 10.7), on both the Child Profile's new "Paiement" section and
 * `SubscriptionDetailDialog`. Fields exactly as this phase's own spec
 * named: "Remaining amount" (read-only), "Amount paid" (an input,
 * defaulting to the full remaining balance but editable down to any
 * smaller positive amount — this is the same dialog used for a first
 * *partial* payment as for a later completing one; there is no
 * separate flow for either). No "Notes" input: the backend
 * auto-generates one ("Paiement complet"/"Paiement partiel de
 * l'abonnement enfant") from whether this payment brings the balance
 * to zero, exactly the wording this phase's own spec example used.
 */
export function CompletePaymentDialog({
  childSubscriptionId,
  remainingAmount,
  triggerLabel,
  onPaid,
}: CompletePaymentDialogProps) {
  const [open, setOpen] = useState(false);
  const [amount, setAmount] = useState(String(remainingAmount));
  const [entryDate, setEntryDate] = useState(todayIsoDate());
  const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>("CASH");

  const { registerSubscriptionPayment, loading } = useRegisterSubscriptionPayment();

  const amountValue = Number(amount);
  const isAmountValid = amount.trim() !== "" && Number.isFinite(amountValue) && amountValue > 0 && amountValue <= remainingAmount;

  function resetForm() {
    setAmount(String(remainingAmount));
    setEntryDate(todayIsoDate());
    setPaymentMethod("CASH");
  }

  function handleOpenChange(nextOpen: boolean) {
    setOpen(nextOpen);
    if (!nextOpen) resetForm();
  }

  async function handleSave() {
    if (!isAmountValid || !entryDate) return;

    try {
      const result = await registerSubscriptionPayment({
        child_subscription_id: childSubscriptionId,
        amount: amountValue,
        entry_date: entryDate,
        payment_method: paymentMethod,
      });
      resetForm();
      setOpen(false);
      toast.success("Paiement enregistré avec succès.");
      onPaid(result);
    } catch (err) {
      console.error("[finance] register_subscription_payment_command failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger render={<Button size="sm" />}>
        <CircleDollarSign className="size-3.5" />
        {triggerLabel}
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{triggerLabel}</DialogTitle>
          <DialogDescription>
            Enregistrez le montant reçu — l'abonnement et les statistiques financières sont mis à jour automatiquement.
          </DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label>Montant restant</Label>
            <Input value={formatPriceFr(remainingAmount)} readOnly disabled />
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="complete-payment-amount">Montant payé (DA)</Label>
            <Input
              id="complete-payment-amount"
              type="number"
              min={0.01}
              max={remainingAmount}
              step="0.01"
              inputMode="decimal"
              value={amount}
              onChange={(event) => setAmount(event.target.value)}
              aria-invalid={amount.trim() !== "" && !isAmountValid}
            />
            {amount.trim() !== "" && !isAmountValid ? (
              <p role="alert" className="text-xs text-destructive">
                Le montant doit être supérieur à 0 et ne peut pas dépasser {formatPriceFr(remainingAmount)}.
              </p>
            ) : null}
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="complete-payment-date-day">Date de paiement</Label>
            <FrenchDateSelect
              idPrefix="complete-payment-date"
              value={entryDate}
              onChange={setEntryDate}
              minYear={CURRENT_YEAR - 1}
              maxYear={CURRENT_YEAR + 1}
            />
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="complete-payment-method">Mode de paiement</Label>
            <Select value={paymentMethod} onValueChange={(value) => setPaymentMethod(value as PaymentMethod)}>
              <SelectTrigger id="complete-payment-method" className="w-full">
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
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={loading}>
            Annuler
          </Button>
          <Button onClick={() => void handleSave()} disabled={loading || !isAmountValid || !entryDate}>
            {loading ? <Loader2 className="size-3.5 animate-spin" /> : <CircleDollarSign className="size-3.5" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
