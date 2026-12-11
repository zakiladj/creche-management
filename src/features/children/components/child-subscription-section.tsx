import { useState, type ReactNode } from "react";
import { Download, Eye, FileText, Loader2 } from "lucide-react";
import { toast } from "sonner";

import type { ClassWithStats } from "@/features/classes/types/class";
import type { ChildParent } from "@/features/parents/types/child-parent";
import { AssignSubscriptionDialog } from "@/features/subscriptions/components/assign-subscription-dialog";
import { RenewSubscriptionDialog } from "@/features/subscriptions/components/renew-subscription-dialog";
import { SubscriptionDetailDialog } from "@/features/subscriptions/components/subscription-detail-dialog";
import { useChildSubscriptions } from "@/features/subscriptions/hooks/use-child-subscriptions";
import { useCurrentChildSubscription } from "@/features/subscriptions/hooks/use-current-child-subscription";
import { useSubscriptionPlansLookup } from "@/features/subscriptions/hooks/use-subscription-plans-lookup";
import {
  openChildSubscriptionReceipt,
  saveChildSubscriptionReceiptAs,
} from "@/features/subscriptions/api/subscriptions-api";
import {
  childSubscriptionStatusLabel,
  formatDateFr,
  formatPriceFr,
  isFirstSubscriptionInHistory,
  isSubscriptionExpired,
  isSubscriptionNearExpiry,
} from "@/features/subscriptions/lib/subscription-format";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import type { Child } from "../types/child";

interface ChildSubscriptionSectionProps {
  child: Child;
  /** Already loaded by `ChildDetailPage` (its own "Classe" card) — reused here to resolve the current subscription's class name without a second fetch. */
  classes: ClassWithStats[];
  /** Already loaded by `ChildDetailPage` via `useChildParents` — reused here (Feature 1's "Parent information if available") without a second fetch. */
  childParents: ChildParent[];
}

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

type ReceiptAction = "print" | "save";

/**
 * "Abonnement" section of the Child Detail page (Phase 10.4, extracted
 * into its own component in Phase 10.4.1 with a renewal action and a
 * full history table; extended in Phase 10.4.2 with a "Voir détail"
 * view and a "Imprimer reçu"/"Télécharger" payment receipt PDF). Three
 * parts: (1) the current subscription (the most recently started one)
 * or "Aucun abonnement actif", with "Voir détail"/"Imprimer
 * reçu"/"Télécharger" always available once a subscription exists, plus
 * "Renouveler" only when it's expired or nearing expiry and "Ajouter un
 * abonnement" always; (2) `SubscriptionDetailDialog`, opened on demand;
 * (3) "Historique abonnement" — every subscription this child has ever
 * had, most recent first, never overwritten by a renewal.
 */
export function ChildSubscriptionSection({ child, classes, childParents }: ChildSubscriptionSectionProps) {
  const {
    subscription: currentSubscription,
    loading: currentLoading,
    reload: reloadCurrent,
  } = useCurrentChildSubscription(child.id);
  const {
    subscriptions: history,
    loading: historyLoading,
    reload: reloadHistory,
  } = useChildSubscriptions(child.id);
  const { plansById } = useSubscriptionPlansLookup();

  const [detailOpen, setDetailOpen] = useState(false);
  const [pendingReceiptAction, setPendingReceiptAction] = useState<ReceiptAction | null>(null);

  function handleChanged() {
    reloadCurrent();
    reloadHistory();
  }

  async function runReceiptAction(action: ReceiptAction, subscriptionId: number) {
    if (pendingReceiptAction) return; // one receipt action in flight at a time
    setPendingReceiptAction(action);
    try {
      if (action === "print") {
        await openChildSubscriptionReceipt(subscriptionId);
      } else {
        await saveChildSubscriptionReceiptAs(subscriptionId);
      }
    } catch (err) {
      console.error(`[subscriptions] receipt action "${action}" failed:`, err);
      toast.error("Impossible de générer le reçu.");
    } finally {
      setPendingReceiptAction(null);
    }
  }

  const needsRenewal =
    currentSubscription !== null &&
    currentSubscription.status === "ACTIVE" &&
    (isSubscriptionExpired(currentSubscription.end_date) || isSubscriptionNearExpiry(currentSubscription.end_date));

  const className = classes.find((cls) => cls.id === child.class_id)?.name ?? null;
  const currentPlan = currentSubscription ? plansById.get(currentSubscription.subscription_id) : undefined;
  // Phase 16.4: the "Ajouter un abonnement" total/preview and the
  // "Voir détail" financial breakdown must both exclude "Frais
  // d'inscription"/"Frais de livres" once the child has any prior
  // subscription history — `history` is already the complete,
  // backend-returned list for this exact child (never paginated), so
  // this is a pure display computation over already-fetched,
  // backend-sourced data, never a second source of truth.
  const hasPreviousSubscription = history.length > 0;
  const isCurrentSubscriptionFirst =
    currentSubscription && !historyLoading ? isFirstSubscriptionInHistory(history, currentSubscription.id) : null;

  return (
    <Card>
      <CardHeader>
        <CardTitle>Abonnement</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        {currentLoading ? (
          <Skeleton className="h-4 w-full max-w-64" />
        ) : (
          <div className="flex flex-wrap items-center justify-between gap-3">
            {currentSubscription ? (
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <DetailField label="Abonnement" value={currentPlan?.title ?? "—"} />
                <DetailField label="Statut" value={childSubscriptionStatusLabel(currentSubscription)} />
                <DetailField label="Date début" value={formatDateFr(currentSubscription.start_date)} />
                <DetailField label="Date fin" value={formatDateFr(currentSubscription.end_date)} />
                <DetailField
                  label="Total final"
                  value={
                    currentSubscription.amount_paid !== null ? formatPriceFr(currentSubscription.amount_paid) : "—"
                  }
                />
              </div>
            ) : (
              <span className="text-sm text-foreground">Aucun abonnement actif</span>
            )}
            <div className="flex flex-wrap gap-2">
              {currentSubscription ? (
                <>
                  <Button variant="outline" size="sm" onClick={() => setDetailOpen(true)}>
                    <Eye className="size-3.5" />
                    Voir détail
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={pendingReceiptAction !== null}
                    onClick={() => void runReceiptAction("print", currentSubscription.id)}
                    aria-label="Imprimer le reçu de paiement"
                  >
                    {pendingReceiptAction === "print" ? (
                      <Loader2 className="size-3.5 animate-spin" />
                    ) : (
                      <FileText className="size-3.5" />
                    )}
                    Imprimer reçu
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={pendingReceiptAction !== null}
                    onClick={() => void runReceiptAction("save", currentSubscription.id)}
                    aria-label="Télécharger le reçu de paiement"
                  >
                    {pendingReceiptAction === "save" ? (
                      <Loader2 className="size-3.5 animate-spin" />
                    ) : (
                      <Download className="size-3.5" />
                    )}
                    Télécharger
                  </Button>
                </>
              ) : null}
              {needsRenewal && currentSubscription ? (
                <RenewSubscriptionDialog
                  childId={child.id}
                  expiringSubscription={currentSubscription}
                  onRenewed={handleChanged}
                />
              ) : null}
              <AssignSubscriptionDialog
                childId={child.id}
                triggerLabel="Ajouter un abonnement"
                hasPreviousSubscription={hasPreviousSubscription}
                onAssigned={handleChanged}
              />
            </div>
          </div>
        )}

        <div className="flex flex-col gap-2">
          <h4 className="text-sm font-medium text-foreground">Historique abonnement</h4>
          {historyLoading ? (
            <Skeleton className="h-9 w-full" />
          ) : history.length === 0 ? (
            <p className="text-sm text-muted-foreground">Aucun abonnement enregistré pour cet enfant.</p>
          ) : (
            <div className="overflow-auto rounded-md border border-border">
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Abonnement</TableHead>
                    <TableHead>Date début</TableHead>
                    <TableHead>Date fin</TableHead>
                    <TableHead>Total final</TableHead>
                    <TableHead>Statut</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {history.map((subscription) => (
                    <TableRow key={subscription.id}>
                      <TableCell className="font-medium text-foreground">
                        {plansById.get(subscription.subscription_id)?.title ?? "—"}
                      </TableCell>
                      <TableCell>{formatDateFr(subscription.start_date)}</TableCell>
                      <TableCell>{formatDateFr(subscription.end_date)}</TableCell>
                      <TableCell>
                        {subscription.amount_paid !== null ? formatPriceFr(subscription.amount_paid) : "—"}
                      </TableCell>
                      <TableCell>{childSubscriptionStatusLabel(subscription)}</TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </div>
          )}
        </div>
      </CardContent>

      {currentSubscription ? (
        <SubscriptionDetailDialog
          open={detailOpen}
          onOpenChange={setDetailOpen}
          child={child}
          className={className}
          childParents={childParents}
          childSubscription={currentSubscription}
          plan={currentPlan}
          onPrintReceipt={() => void runReceiptAction("print", currentSubscription.id)}
          onSaveReceipt={() => void runReceiptAction("save", currentSubscription.id)}
          printing={pendingReceiptAction !== null}
          onPaid={handleChanged}
          isFirstSubscription={isCurrentSubscriptionFirst}
        />
      ) : null}
    </Card>
  );
}
