import { useEffect, useState } from "react";
import { Loader2 } from "lucide-react";
import { toast } from "sonner";

import { useChild } from "@/features/children/hooks/use-child";
import { useChildParents } from "@/features/parents/hooks/use-child-parents";
import { Dialog, DialogContent } from "@/components/ui/dialog";

import { SubscriptionDetailDialog } from "./subscription-detail-dialog";
import { useChildSubscription } from "../hooks/use-child-subscription";
import { useSubscriptionClassification } from "../hooks/use-subscription-classification";
import { openChildSubscriptionReceipt, saveChildSubscriptionReceiptAs } from "../api/subscriptions-api";
import type { ChildSubscriptionOverviewRow, SubscriptionPlan } from "../types/subscription";

interface SubscriptionRowDetailDialogProps {
  /** Only ever mounted while a row's "Voir détail" is open (see `SubscriptionsPage`) — never rendered for a `null` row. */
  row: ChildSubscriptionOverviewRow;
  onOpenChange: (open: boolean) => void;
  /** Already loaded once, page-level, by `useSubscriptionPlansLookup` — reused here instead of a second fetch. */
  plansById: Map<number, SubscriptionPlan>;
}

/**
 * Lazily loads everything the *existing*, unmodified
 * `SubscriptionDetailDialog` needs for one Subscription Monitoring row
 * (Phase 10.6) — the list itself only carries display fields, not the
 * full `Child`/`ChildParent[]`/`ChildSubscription` records that dialog
 * expects, so this container fetches them only once "Voir détail" is
 * actually clicked, exactly the "reuse the existing component, do not
 * rebuild it" instruction this phase's spec gives. Reuses
 * `useChildSubscription` (this phase's own new lazy-by-id hook) rather
 * than `useCurrentChildSubscription`, so it always shows the *exact*
 * row that was clicked even if a concurrent action elsewhere changed
 * what "current" now means for that child.
 */
export function SubscriptionRowDetailDialog({ row, onOpenChange, plansById }: SubscriptionRowDetailDialogProps) {
  const [printing, setPrinting] = useState(false);
  const { child, loading: childLoading, notFound } = useChild(row.child_id);
  const { childParents } = useChildParents(row.child_id);
  const { childSubscription, loading: subscriptionLoading, reload: reloadSubscription } = useChildSubscription(
    row.child_subscription_id,
  );
  const { classification } = useSubscriptionClassification(row.child_subscription_id);

  const loading = childLoading || subscriptionLoading;

  useEffect(() => {
    if (!loading && (notFound || childSubscription === null)) {
      toast.error("Impossible de charger le détail de cet abonnement.");
      onOpenChange(false);
    }
  }, [loading, notFound, childSubscription, onOpenChange]);

  async function runReceiptAction(action: "print" | "save") {
    if (printing) return;
    setPrinting(true);
    try {
      if (action === "print") {
        await openChildSubscriptionReceipt(row.child_subscription_id);
      } else {
        await saveChildSubscriptionReceiptAs(row.child_subscription_id);
      }
    } catch (err) {
      console.error(`[subscriptions] receipt action "${action}" failed:`, err);
      toast.error("Impossible de générer le reçu.");
    } finally {
      setPrinting(false);
    }
  }

  if (loading || child === null || childSubscription === null) {
    return (
      <Dialog open onOpenChange={onOpenChange}>
        <DialogContent className="flex items-center justify-center py-10">
          <Loader2 className="size-5 animate-spin text-muted-foreground" />
        </DialogContent>
      </Dialog>
    );
  }

  return (
    <SubscriptionDetailDialog
      open
      onOpenChange={onOpenChange}
      child={child}
      className={row.class_name}
      childParents={childParents}
      childSubscription={childSubscription}
      plan={plansById.get(row.subscription_id)}
      onPrintReceipt={() => void runReceiptAction("print")}
      onSaveReceipt={() => void runReceiptAction("save")}
      printing={printing}
      onPaid={reloadSubscription}
      isFirstSubscription={classification !== null ? classification === "FIRST_SUBSCRIPTION" : null}
    />
  );
}
