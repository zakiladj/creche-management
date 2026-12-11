import { useMemo, useState } from "react";
import { Eye, RotateCcw } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { FrenchDateSelect } from "@/components/shared/french-date-select";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Wallet } from "lucide-react";

import { useCashSessions } from "../hooks/use-cash";
import { CASH_SESSION_STATUS_LABELS, formatDateTimeFr, formatSignedPriceFr } from "../lib/cash-format";
import { formatPriceFr } from "../lib/finance-format";
import type { CashSessionStatus, CashSessionsListParams } from "../types/cash";
import { FinancialTransactionsPagination } from "./financial-transactions-pagination";

const ALL = "ALL" as const;
type StatusFilter = CashSessionStatus | typeof ALL;
const CURRENT_YEAR = new Date().getFullYear();
const HEADERS = ["Caisse", "Statut", "Ouverte le", "Ouverte par", "Fermée le", "Fermée par", "Fond", "Solde théorique", "Solde réel", "Écart", "Actions"];

interface CashHistoryCardProps {
  selectedSessionId: number | null;
  onSelect: (sessionId: number) => void;
  /** Bumped by the page after a mutation so the list re-fetches from SQLite. */
  refreshKey: number;
}

/** "Historique des caisses" — database-side filtered, sorted (newest first) and paginated; never loads every session. */
export function CashHistoryCard({ selectedSessionId, onSelect, refreshKey }: CashHistoryCardProps) {
  const [status, setStatus] = useState<StatusFilter>(ALL);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(10);

  const params = useMemo<CashSessionsListParams>(
    () => ({
      page,
      page_size: pageSize,
      status: status === ALL ? undefined : status,
      date_from: dateFrom || undefined,
      date_to: dateTo || undefined,
      sort_by: "opened_at",
      sort_direction: "DESC",
    }),
    [page, pageSize, status, dateFrom, dateTo],
  );
  const { data, loading, error, reload } = useCashSessions(params, refreshKey);
  const isFiltered = status !== ALL || dateFrom !== "" || dateTo !== "";

  function reset() {
    setStatus(ALL);
    setDateFrom("");
    setDateTo("");
    setPage(1);
  }

  return (
    <Card>
      <CardContent className="flex flex-col gap-4">
        <h3 className="text-sm font-medium text-foreground">Historique des caisses</h3>
        <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="cash-history-status">Statut</Label>
            <Select value={status} onValueChange={(value) => { setStatus((value ?? ALL) as StatusFilter); setPage(1); }}>
              <SelectTrigger id="cash-history-status" className="w-full sm:w-44">
                <SelectValue>{(raw: StatusFilter) => (raw === ALL ? "Tous les statuts" : CASH_SESSION_STATUS_LABELS[raw])}</SelectValue>
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={ALL}>Tous les statuts</SelectItem>
                <SelectItem value="OPEN">{CASH_SESSION_STATUS_LABELS.OPEN}</SelectItem>
                <SelectItem value="CLOSED">{CASH_SESSION_STATUS_LABELS.CLOSED}</SelectItem>
              </SelectContent>
            </Select>
          </div>
          <div className="flex flex-col gap-1.5">
            <Label>Ouverte entre le / et le</Label>
            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
              <FrenchDateSelect idPrefix="cash-history-from" value={dateFrom} onChange={(value) => { setDateFrom(value); setPage(1); }} minYear={CURRENT_YEAR - 5} maxYear={CURRENT_YEAR + 1} />
              <FrenchDateSelect idPrefix="cash-history-to" value={dateTo} onChange={(value) => { setDateTo(value); setPage(1); }} minYear={CURRENT_YEAR - 5} maxYear={CURRENT_YEAR + 1} />
            </div>
          </div>
          <Button variant="outline" onClick={reset} aria-label="Réinitialiser les filtres">
            <RotateCcw className="size-3.5" />
            Réinitialiser
          </Button>
        </div>

        {error ? (
          <ErrorState title="Impossible de charger l'historique des caisses." description={error} onRetry={reload} />
        ) : data === null ? (
          <p className="text-sm text-muted-foreground">Chargement…</p>
        ) : data.items.length === 0 ? (
          <EmptyState icon={Wallet} title={isFiltered ? "Aucun résultat" : "Aucune caisse"} description={isFiltered ? "Modifiez vos filtres." : "Les caisses ouvertes apparaîtront ici."} />
        ) : (
          <div className={loading ? "opacity-60 transition-opacity" : "transition-opacity"}>
            <Table>
              <TableHeader>
                <TableRow>
                  {HEADERS.map((label) => (
                    <TableHead key={label}>{label}</TableHead>
                  ))}
                </TableRow>
              </TableHeader>
              <TableBody>
                {data.items.map((session) => (
                  <TableRow key={session.id} data-state={session.id === selectedSessionId ? "selected" : undefined}>
                    <TableCell className="font-medium">n°{session.id}</TableCell>
                    <TableCell>
                      <Badge variant={session.status === "OPEN" ? "success" : "secondary"}>{CASH_SESSION_STATUS_LABELS[session.status]}</Badge>
                    </TableCell>
                    <TableCell className="whitespace-nowrap">{formatDateTimeFr(session.opened_at)}</TableCell>
                    <TableCell>{session.opened_by_name}</TableCell>
                    <TableCell className="whitespace-nowrap">{session.closed_at ? formatDateTimeFr(session.closed_at) : "—"}</TableCell>
                    <TableCell>{session.closed_by_name ?? "—"}</TableCell>
                    <TableCell className="whitespace-nowrap">{formatPriceFr(session.opening_amount)}</TableCell>
                    <TableCell className="whitespace-nowrap">{formatPriceFr(session.theoretical_balance)}</TableCell>
                    <TableCell className="whitespace-nowrap">{session.counted_amount !== null ? formatPriceFr(session.counted_amount) : "—"}</TableCell>
                    <TableCell className={`whitespace-nowrap font-medium ${session.difference_amount ? "text-destructive" : ""}`}>
                      {session.difference_amount !== null ? formatSignedPriceFr(session.difference_amount) : "—"}
                    </TableCell>
                    <TableCell>
                      <Button variant="outline" size="sm" onClick={() => onSelect(session.id)} aria-label={`Voir les mouvements de la caisse ${session.id}`}>
                        <Eye />
                        Voir
                      </Button>
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
            <FinancialTransactionsPagination
              page={data.page}
              pageSize={data.page_size}
              totalItems={data.total_items}
              totalPages={data.total_pages}
              onPageChange={setPage}
              onPageSizeChange={(next) => { setPageSize(next); setPage(1); }}
            />
          </div>
        )}
      </CardContent>
    </Card>
  );
}
