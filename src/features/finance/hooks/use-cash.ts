import { useCallback, useEffect, useRef, useState } from "react";

import { getCurrentCashSession, listCashMovements, listCashSessions, listUnassignedCashTransactions } from "../api/cash-api";
import type { CashMovement, CashSession, CashSessionsListParams, UnassignedCashSummary } from "../types/cash";
import type { PagedResult } from "../types/finance";

interface Loaded<T> {
  data: T | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/**
 * One race-safe fetch hook for every cash read. A superseded in-flight
 * request is discarded, and a background `reload()` keeps the previous
 * data on screen (it never blanks the page — the lesson of the Restore
 * lifecycle bug). Reads happen on mount / parameter change / explicit
 * reload only — no polling.
 */
function useCashQuery<T>(fetcher: () => Promise<T>, deps: unknown[], failure: string): Loaded<T> {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);
    fetcher()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] cash read failed:", err);
        setError(failure);
        setLoading(false);
      });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);
  return { data, loading, error, reload };
}

export function useCurrentCashSession(): Loaded<CashSession | null> & { data: CashSession | null } {
  const result = useCashQuery<CashSession | null>(getCurrentCashSession, [], "Impossible de charger la caisse.");
  return result as Loaded<CashSession | null> & { data: CashSession | null };
}

export function useCashSessions(params: CashSessionsListParams, refreshKey = 0): Loaded<PagedResult<CashSession>> {
  return useCashQuery(() => listCashSessions(params), [params, refreshKey], "Impossible de charger l'historique des caisses.");
}

export function useCashMovements(sessionId: number | null, page: number, pageSize: number): Loaded<PagedResult<CashMovement>> {
  return useCashQuery(
    () => (sessionId === null ? Promise.resolve({ items: [], page, page_size: pageSize, total_items: 0, total_pages: 0 }) : listCashMovements(sessionId, page, pageSize)),
    [sessionId, page, pageSize],
    "Impossible de charger les mouvements.",
  );
}

export function useUnassignedCash(): Loaded<UnassignedCashSummary> {
  return useCashQuery(listUnassignedCashTransactions, [], "Impossible de charger les opérations non affectées.");
}
