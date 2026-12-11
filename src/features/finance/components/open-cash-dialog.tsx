import { useState } from "react";
import { Loader2, Wallet } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

import { openCashSession } from "../api/cash-api";
import { toCashErrorMessage } from "../lib/cash-format";
import { parseAmountInput } from "../schemas/expense-schema";

interface OpenCashDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChanged: () => void;
}

/** "Ouvrir la caisse" — the opening fund is only the physical starting cash, never revenue. */
export function OpenCashDialog({ open, onOpenChange, onChanged }: OpenCashDialogProps) {
  const [amount, setAmount] = useState("");
  const [notes, setNotes] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const parsed = parseAmountInput(amount);
  const valid = amount.trim() !== "" && Number.isFinite(parsed) && parsed >= 0;

  function handleOpenChange(next: boolean) {
    onOpenChange(next);
    if (!next) {
      setAmount("");
      setNotes("");
    }
  }

  async function handleSubmit() {
    if (!valid || submitting) return;
    setSubmitting(true);
    try {
      await openCashSession(parsed, notes.trim() || null);
      toast.success("Caisse ouverte.");
      handleOpenChange(false);
      onChanged();
    } catch (err) {
      console.error("[finance] open_cash_session_command failed:", err);
      toast.error(toCashErrorMessage(err, "Impossible d'ouvrir la caisse."));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Ouvrir la caisse</DialogTitle>
          <DialogDescription>Indiquez le fond de caisse (espèces présentes au départ). Ce n'est ni un revenu ni une charge.</DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-opening-amount">Fond de caisse (DA)</Label>
            <Input id="cash-opening-amount" inputMode="decimal" value={amount} onChange={(event) => setAmount(event.target.value)} aria-invalid={amount.trim() !== "" && !valid} />
            {amount.trim() !== "" && !valid ? <p role="alert" className="text-xs text-destructive">Le fond de caisse ne peut pas être négatif.</p> : null}
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-opening-notes">Observation (optionnel)</Label>
            <Textarea id="cash-opening-notes" rows={2} maxLength={1000} value={notes} onChange={(event) => setNotes(event.target.value)} />
          </div>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={submitting}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={!valid || submitting}>
            {submitting ? <Loader2 className="size-3.5 animate-spin" /> : <Wallet className="size-3.5" />}
            Ouvrir la caisse
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
