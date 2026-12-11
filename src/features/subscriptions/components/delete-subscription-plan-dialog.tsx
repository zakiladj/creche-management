import { useState } from "react";
import { Loader2, Trash2 } from "lucide-react";
import { toast } from "sonner";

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

import { useDeleteSubscriptionPlan } from "../hooks/use-delete-subscription-plan";
import type { SubscriptionApiError, SubscriptionPlan } from "../types/subscription";

interface DeleteSubscriptionPlanDialogProps {
  plan: SubscriptionPlan;
  /** Called after a successful delete, so the caller can re-fetch the list and close the dialog (rule 54). */
  onDeleted: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError?.kind === "Validation" || apiError?.kind === "Database") {
    // A plan referenced by any `child_subscriptions` row is blocked at
    // the database level (no `ON DELETE` clause, migration 0009) —
    // this surfaces as a raw `AppError::Database` today, same
    // precedent `delete_class` already established for an in-use
    // teacher, so this message stays generic rather than parsing the
    // raw SQLite constraint text.
    return "Impossible de supprimer cet abonnement : des enfants y sont peut-être encore inscrits.";
  }
  return "Impossible de supprimer cet abonnement.";
}

/**
 * "Supprimer" action on the Subscription Plans list (Phase 10.4) — a
 * confirmation step in front of `useDeleteSubscriptionPlan`, mirroring
 * `DissociateParentDialog`'s confirm-before-destructive-action shape.
 * A genuine hard delete: the row (and any `child_subscriptions` rows
 * that still reference it) is protected by the database itself, not
 * by this dialog — see migration 0009's own note on that foreign key.
 */
export function DeleteSubscriptionPlanDialog({ plan, onDeleted }: DeleteSubscriptionPlanDialogProps) {
  const [open, setOpen] = useState(false);
  const { deleteSubscriptionPlan, loading } = useDeleteSubscriptionPlan();

  async function handleConfirm() {
    try {
      await deleteSubscriptionPlan(plan.id);
      setOpen(false);
      onDeleted();
    } catch (err) {
      console.error("[subscriptions] delete_subscription_plan_command failed:", err);
      toast.error(toErrorMessage(err));
    }
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="destructive" size="sm" aria-label={`Supprimer ${plan.title}`} />}>
        <Trash2 className="size-3.5" />
        Supprimer
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Supprimer l'abonnement</DialogTitle>
          <DialogDescription>
            Voulez-vous vraiment supprimer « {plan.title} » ? Cette action est irréversible. La suppression sera
            refusée si des enfants sont encore inscrits à cet abonnement.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={() => setOpen(false)} disabled={loading}>
            Annuler
          </Button>
          <Button variant="destructive" onClick={() => void handleConfirm()} disabled={loading}>
            {loading ? <Loader2 className="size-3.5 animate-spin" /> : <Trash2 className="size-3.5" />}
            Confirmer
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
