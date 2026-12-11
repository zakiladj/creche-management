import { useState } from "react";
import { Loader2, Lock } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

import { closeCashSession } from "../api/cash-api";
import { describeDifference, formatSignedPriceFr, toCashErrorMessage } from "../lib/cash-format";
import { formatPriceFr } from "../lib/finance-format";
import { parseAmountInput } from "../schemas/expense-schema";
import type { CashSession } from "../types/cash";

interface CloseCashDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  session: CashSession;
  onChanged: () => void;
}

/**
 * "Clôturer la caisse" — shows the theoretical balance, takes the counted
 * cash, and previews the difference. The preview is a courtesy: the
 * backend recomputes the theoretical balance and the difference itself,
 * inside the closing transaction. Closing is final (no reopening).
 */
export function CloseCashDialog({ open, onOpenChange, session, onChanged }: CloseCashDialogProps) {
  const [counted, setCounted] = useState("");
  const [notes, setNotes] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const parsed = parseAmountInput(counted);
  const valid = counted.trim() !== "" && Number.isFinite(parsed) && parsed >= 0;
  const previewDifference = valid ? Math.round((parsed - session.theoretical_balance) * 100) / 100 : null;

  function handleOpenChange(next: boolean) {
    onOpenChange(next);
    if (!next) {
      setCounted("");
      setNotes("");
    }
  }

  async function handleSubmit() {
    if (!valid || submitting) return;
    setSubmitting(true);
    try {
      const closed = await closeCashSession(session.id, parsed, notes.trim() || null);
      toast.success(closed.difference_amount === 0 ? "Caisse clôturée — équilibrée." : "Caisse clôturée.");
      handleOpenChange(false);
      onChanged();
    } catch (err) {
      console.error("[finance] close_cash_session_command failed:", err);
      toast.error(toCashErrorMessage(err, "Impossible de clôturer la caisse."));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Clôturer la caisse</DialogTitle>
          <DialogDescription>Comptez les espèces présentes, saisissez le montant, puis validez. La clôture est définitive.</DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-3">
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 rounded-md border border-border p-3 text-sm">
            <dt className="text-muted-foreground">Fond initial</dt>
            <dd className="text-right">{formatPriceFr(session.opening_amount)}</dd>
            <dt className="text-muted-foreground">Total entrées espèces</dt>
            <dd className="text-right">{formatPriceFr(session.cash_in_total)}</dd>
            <dt className="text-muted-foreground">Total sorties espèces</dt>
            <dd className="text-right">{formatPriceFr(session.cash_out_total)}</dd>
            <dt className="font-medium text-foreground">Solde théorique</dt>
            <dd className="text-right font-semibold text-foreground">{formatPriceFr(session.theoretical_balance)}</dd>
          </dl>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-counted-amount">Solde réel compté (DA)</Label>
            <Input id="cash-counted-amount" inputMode="decimal" value={counted} onChange={(event) => setCounted(event.target.value)} aria-invalid={counted.trim() !== "" && !valid} />
            {counted.trim() !== "" && !valid ? <p role="alert" className="text-xs text-destructive">Le solde réel compté ne peut pas être négatif.</p> : null}
            {previewDifference !== null ? (
              <p className={`text-sm ${previewDifference === 0 ? "text-success" : "text-destructive"}`}>
                Écart : {formatSignedPriceFr(previewDifference)} — {describeDifference(previewDifference)}
              </p>
            ) : null}
          </div>

          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-closing-notes">Observation (optionnel)</Label>
            <Textarea id="cash-closing-notes" rows={2} maxLength={1000} value={notes} onChange={(event) => setNotes(event.target.value)} />
          </div>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)} disabled={submitting}>
            Annuler
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={!valid || submitting}>
            {submitting ? <Loader2 className="size-3.5 animate-spin" /> : <Lock className="size-3.5" />}
            Clôturer la caisse
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
