import { AssignSubscriptionDialog } from "./assign-subscription-dialog";
import { addDaysToIsoDate } from "../lib/subscription-format";
import type { ChildSubscription } from "../types/subscription";

interface RenewSubscriptionDialogProps {
  childId: number;
  /** The subscription being renewed — its own plan and end date seed the renewal's defaults. */
  expiringSubscription: ChildSubscription;
  /** Called once the child has been re-assigned, so the caller can close the dialog and refresh (rule 54). */
  onRenewed: (subscription: ChildSubscription) => void;
}

/**
 * "Renouveler" action on the Child Detail page (Phase 10.4.1), shown
 * only when the child's current subscription is expired or nearing
 * expiry (see `isSubscriptionExpired`/`isSubscriptionNearExpiry` in
 * `child-subscription-section.tsx`). A renewal is structurally
 * identical to a fresh assignment — a brand-new `child_subscriptions`
 * row via the same `assign_subscription_to_child` command — so this is
 * a thin wrapper around `AssignSubscriptionDialog`, not a separate
 * backend path: it only changes the *defaults* (same plan as before,
 * start date the day right after the expiring subscription's own
 * `end_date`) and the trigger's label/emphasis. It never touches, and
 * cannot touch, the previous `child_subscriptions` row — the old
 * history stays exactly as it was, a new row is simply inserted
 * alongside it.
 *
 * Always passes `hasPreviousSubscription` (Phase 16.4): renewing an
 * `expiringSubscription` that already exists is itself proof the
 * child has prior history, so "Frais d'inscription"/"Frais de livres"
 * never apply here — the backend's own receipt generation enforces
 * this independently regardless of what this component computes.
 */
export function RenewSubscriptionDialog({ childId, expiringSubscription, onRenewed }: RenewSubscriptionDialogProps) {
  return (
    <AssignSubscriptionDialog
      childId={childId}
      triggerLabel="Renouveler"
      triggerVariant="default"
      dialogTitle="Renouveler l'abonnement"
      dialogDescription="Confirmez ou changez la formule et la date de début du renouvellement. Un nouvel abonnement est créé ; l'historique précédent est conservé tel quel."
      defaultSubscriptionId={expiringSubscription.subscription_id}
      defaultStartDate={addDaysToIsoDate(expiringSubscription.end_date, 1)}
      hasPreviousSubscription
      onAssigned={onRenewed}
    />
  );
}
