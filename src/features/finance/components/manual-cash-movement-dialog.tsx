import { useState } from "react";
import { Loader2, Plus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";

import { createManualCashMovement } from "../api/cash-api";
import { CASH_MOVEMENT_TYPE_LABELS, MANUAL_MOVEMENT_TYPES, toCashErrorMessage } from "../lib/cash-format";
import { parseAmountInput } from "../schemas/expense-schema";
import type { ManualCashMovementType } from "../types/cash";

interface ManualCashMovementDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChanged: () => void;
}

/**
 * "Mouvement de caisse" — a manual movement moves cash only. It never
 * becomes a revenue or a charge (use the Paiements / Charges screens for
 * those); the amount is always positive and its direction comes from the
 * chosen type.
 */
export function ManualCashMovementDialog({ open, onOpenChange, onChanged }: ManualCashMovementDialogProps) {
  const [type, setType] = useState<ManualCashMovementType>("MANUAL_CASH_IN");
  const [amount, setAmount] = useState("");
  const [reason, setReason] = useState("");
  const [notes, setNotes] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const parsed = parseAmountInput(amount);
  const valid = amount.trim() !== "" && Number.isFinite(parsed) && parsed > 0 && reason.trim() !== "";

  function handleOpenChange(next: boolean) {
    onOpenChange(next);
    if (!next) {
      setType("MANUAL_CASH_IN");
      setAmount("");
      setReason("");
      setNotes("");
    }
  }

  async function handleSubmit() {
    if (!valid || submitting) return;
    setSubmitting(true);
    try {
      await createManualCashMovement(type, parsed, reason.trim(), notes.trim() || null);
      toast.success("Mouvement de caisse enregistré.");
      handleOpenChange(false);
      onChanged();
    } catch (err) {
      console.error("[finance] create_manual_cash_movement_command failed:", err);
      toast.error(toCashErrorMessage(err, "Impossible d'enregistrer le mouvement."));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Mouvement de caisse</DialogTitle>
          <DialogDescription>
            Un mouvement manuel modifie uniquement les espèces en caisse : il n'est ni un revenu ni une charge et n'affecte pas le Résultat net.
          </DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-movement-type">Type</Label>
            <Select value={type} onValueChange={(value) => setType((value ?? "MANUAL_CASH_IN") as ManualCashMovementType)}>
              <SelectTrigger id="cash-movement-type" className="w-full">
                <SelectValue>{(raw: ManualCashMovementType) => CASH_MOVEMENT_TYPE_LABELS[raw]}</SelectValue>
              </SelectTrigger>
              <SelectContent>
                {MANUAL_MOVEMENT_TYPES.map((value) => (
                  <SelectItem key={value} value={value}>
                    {CASH_MOVEMENT_TYPE_LABELS[value]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-movement-amount">Montant (DA)</Label>
            <Input id="cash-movement-amount" inputMode="decimal" value={amount} onChange={(event) => setAmount(event.target.value)} aria-invalid={amount.trim() !== "" && !(parsed > 0)} />
            {amount.trim() !== "" && !(parsed > 0) ? <p role="alert" className="text-xs text-destructive">Le montant doit être supérieur à zéro.</p> : null}
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-movement-reason">Motif</Label>
            <Input id="cash-movement-reason" maxLength={200} value={reason} onChange={(event) => setReason(event.target.value)} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-movement-notes">Notes (optionnel)</Label>
            <Textarea id="cash-movement-notes" rows={2} maxLength={1000} value={notes} onChange={(event) => setNotes(event.target.value)} />
          </div>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={submitting}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={!valid || submitting}>
            {submitting ? <Loader2 className="size-3.5 animate-spin" /> : <Plus className="size-3.5" />}
            Enregistrer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
