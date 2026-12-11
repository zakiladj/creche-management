import { useState } from "react";
import { AlertTriangle, Ban, Loader2, Lock, Plus, Wallet } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { usePermission } from "@/features/auth/hooks/use-permission";

import { cancelCashMovement } from "../api/cash-api";
import { CashHistoryCard } from "../components/cash-history-card";
import { CashMovementsTable } from "../components/cash-movements-table";
import { CashSessionSummary } from "../components/cash-session-summary";
import { CloseCashDialog } from "../components/close-cash-dialog";
import { FinancialTransactionsPagination } from "../components/financial-transactions-pagination";
import { ManualCashMovementDialog } from "../components/manual-cash-movement-dialog";
import { OpenCashDialog } from "../components/open-cash-dialog";
import { useCashMovements, useCurrentCashSession, useUnassignedCash } from "../hooks/use-cash";
import { CASH_MOVEMENT_TYPE_LABELS, toCashErrorMessage } from "../lib/cash-format";
import { formatDateFr, formatPriceFr } from "../lib/finance-format";
import type { CashMovement } from "../types/cash";
import { useCashSession } from "../hooks/use-cash-session";

/**
 * "Gestion de la caisse" (Phase 19) at `/finance/cash` — the physical
 * cash register: open a session with a fund, see the live theoretical
 * balance, add manual movements, close with the counted cash, browse
 * history. Cash balance is liquidity, kept entirely separate from
 * Revenus / Charges / Résultat net. Every figure comes from the backend;
 * mutations need `FINANCE` manage rights (backend-enforced — the buttons
 * are only hidden here for clarity).
 */
export function CashPage() {
  const { manage: canManage } = usePermission("FINANCE");
  const current = useCurrentCashSession();
  const unassigned = useUnassignedCash();

  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [historyRefresh, setHistoryRefresh] = useState(0);
  const [movementPage, setMovementPage] = useState(1);
  const [movementPageSize, setMovementPageSize] = useState(25);

  const [openDialog, setOpenDialog] = useState(false);
  const [closeDialog, setCloseDialog] = useState(false);
  const [movementDialog, setMovementDialog] = useState(false);
  const [cancelTarget, setCancelTarget] = useState<CashMovement | null>(null);
  const [cancelReason, setCancelReason] = useState("");
  const [cancelling, setCancelling] = useState(false);

  const currentSession = current.data;
  const activeSessionId = selectedId ?? currentSession?.id ?? null;
  const viewingCurrent = activeSessionId !== null && activeSessionId === currentSession?.id;

  const selected = useCashSession(selectedId !== null && !viewingCurrent ? selectedId : null);
  const displayedSession = viewingCurrent ? currentSession : selected.data;
  const movements = useCashMovements(activeSessionId, movementPage, movementPageSize);

  function refreshAll() {
    current.reload();
    unassigned.reload();
    movements.reload();
    selected.reload();
    setHistoryRefresh((value) => value + 1);
  }

  function selectSession(id: number) {
    setSelectedId(id);
    setMovementPage(1);
  }

  async function handleConfirmCancel() {
    if (!cancelTarget || cancelling) return;
    setCancelling(true);
    try {
      await cancelCashMovement(cancelTarget.id, cancelReason.trim() || null);
      toast.success("Mouvement annulé.");
      setCancelTarget(null);
      setCancelReason("");
      refreshAll();
    } catch (err) {
      console.error("[finance] cancel_cash_movement_command failed:", err);
      toast.error(toCashErrorMessage(err, "Impossible d'annuler le mouvement."));
    } finally {
      setCancelling(false);
    }
  }

  return (
    <div className="flex flex-col gap-5">
      <PageHeader title="Gestion de la caisse" subtitle="Espèces en caisse : fond, entrées, sorties, clôture. Distinct du résultat financier." />

      {current.error ? (
        <ErrorState title="Impossible de charger la caisse." description={current.error} onRetry={current.reload} />
      ) : (
        <Card>
          <CardContent className="flex flex-col gap-4">
            {current.loading && currentSession === null ? (
              <p className="text-sm text-muted-foreground">Chargement…</p>
            ) : currentSession === null ? (
              <EmptyState
                icon={Wallet}
                title="Aucune caisse ouverte"
                description={canManage ? "Ouvrez la caisse pour suivre les espèces de la journée." : "Aucune caisse n'est actuellement ouverte."}
              />
            ) : (
              <CashSessionSummary session={currentSession} />
            )}
            <div className="flex flex-wrap gap-2">
              {canManage && currentSession === null ? (
                <Button onClick={() => setOpenDialog(true)}>
                  <Wallet className="size-3.5" />
                  Ouvrir la caisse
                </Button>
              ) : null}
              {canManage && currentSession !== null ? (
                <>
                  <Button onClick={() => setCloseDialog(true)}>
                    <Lock className="size-3.5" />
                    Clôturer la caisse
                  </Button>
                  <Button variant="outline" onClick={() => setMovementDialog(true)}>
                    <Plus className="size-3.5" />
                    Ajouter un mouvement manuel
                  </Button>
                </>
              ) : null}
              {currentSession !== null && !viewingCurrent ? (
                <Button variant="outline" onClick={() => setSelectedId(null)}>
                  Voir les mouvements de la caisse en cours
                </Button>
              ) : null}
            </div>
          </CardContent>
        </Card>
      )}

      {unassigned.data && unassigned.data.count > 0 ? (
        <Card>
          <CardContent className="flex flex-col gap-2">
            <h3 className="flex items-center gap-2 text-sm font-medium text-foreground">
              <AlertTriangle className="size-4 text-warning" />
              {unassigned.data.count} opération{unassigned.data.count > 1 ? "s" : ""} en espèces non affectée{unassigned.data.count > 1 ? "s" : ""} à une caisse
            </h3>
            <p className="text-xs text-muted-foreground">
              Enregistrée{unassigned.data.count > 1 ? "s" : ""} alors qu'aucune caisse n'était ouverte. Elles ne sont rattachées à aucune caisse et n'affectent aucun solde.
            </p>
            <ul className="flex flex-col gap-1 text-sm">
              {unassigned.data.items.map((item) => (
                <li key={item.transaction_id} className="flex flex-wrap items-center gap-2 text-muted-foreground">
                  <span className="font-medium text-foreground">{item.reference}</span>
                  <span>{formatDateFr(item.entry_date)}</span>
                  <span>{item.direction === "IN" ? "Entrée" : "Sortie"} {formatPriceFr(item.amount)}</span>
                  {item.description ? <span className="truncate">— {item.description}</span> : null}
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>
      ) : null}

      {activeSessionId !== null ? (
        <Card>
          <CardContent className="flex flex-col gap-4">
            {!viewingCurrent && displayedSession ? <CashSessionSummary session={displayedSession} /> : null}
            <h3 className="text-sm font-medium text-foreground">Mouvements — caisse n°{activeSessionId}</h3>
            {movements.error ? (
              <ErrorState title="Impossible de charger les mouvements." description={movements.error} onRetry={movements.reload} />
            ) : movements.data === null ? (
              <p className="text-sm text-muted-foreground">Chargement…</p>
            ) : movements.data.items.length === 0 ? (
              <EmptyState icon={Wallet} title="Aucun mouvement" description="Les paiements et charges en espèces, ainsi que les mouvements manuels, apparaîtront ici." />
            ) : (
              <div className={movements.loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
                <CashMovementsTable data={movements.data.items} canCancel={canManage && displayedSession?.status === "OPEN"} onCancel={setCancelTarget} />
                <FinancialTransactionsPagination
                  page={movements.data.page}
                  pageSize={movements.data.page_size}
                  totalItems={movements.data.total_items}
                  totalPages={movements.data.total_pages}
                  onPageChange={setMovementPage}
                  onPageSizeChange={(next) => {
                    setMovementPageSize(next);
                    setMovementPage(1);
                  }}
                />
              </div>
            )}
          </CardContent>
        </Card>
      ) : null}

      <CashHistoryCard selectedSessionId={activeSessionId} onSelect={selectSession} refreshKey={historyRefresh} />

      <OpenCashDialog open={openDialog} onOpenChange={setOpenDialog} onChanged={refreshAll} />
      {currentSession ? <CloseCashDialog open={closeDialog} onOpenChange={setCloseDialog} session={currentSession} onChanged={() => { setSelectedId(null); refreshAll(); }} /> : null}
      <ManualCashMovementDialog open={movementDialog} onOpenChange={setMovementDialog} onChanged={refreshAll} />

      <Dialog open={cancelTarget !== null} onOpenChange={(next) => (!next && !cancelling ? setCancelTarget(null) : undefined)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Annuler ce mouvement ?</DialogTitle>
            <DialogDescription>
              {cancelTarget ? `${CASH_MOVEMENT_TYPE_LABELS[cancelTarget.movement_type]} — ${formatPriceFr(cancelTarget.amount)}. ` : ""}
              Le mouvement restera visible dans l'historique mais ne sera plus compté dans le solde.
            </DialogDescription>
          </DialogHeader>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-cancel-reason">Motif (optionnel)</Label>
            <Input id="cash-cancel-reason" maxLength={200} value={cancelReason} onChange={(event) => setCancelReason(event.target.value)} />
          </div>
          <DialogFooter>
            <Button variant="outline" onClick={() => setCancelTarget(null)} disabled={cancelling}>
              Retour
            </Button>
            <Button variant="destructive" onClick={() => void handleConfirmCancel()} disabled={cancelling}>
              {cancelling ? <Loader2 className="size-3.5 animate-spin" /> : <Ban className="size-3.5" />}
              Annuler le mouvement
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
