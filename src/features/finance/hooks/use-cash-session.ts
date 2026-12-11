import { useCallback, useEffect, useRef, useState } from "react";

import { getCashSession } from "../api/cash-api";
import type { CashSession } from "../types/cash";

/** One session by id (for a history row being inspected). `null` id = nothing to fetch. Race-safe; a reload keeps the previous data. */
export function useCashSession(sessionId: number | null): { data: CashSession | null; reload: () => void } {
  const [data, setData] = useState<CashSession | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (sessionId === null) {
      setData(null);
      return;
    }
    const requestId = ++latestRequestId.current;
    getCashSession(sessionId)
      .then((session) => {
        if (requestId === latestRequestId.current) setData(session);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] get_cash_session_command failed:", err);
        setData(null);
      });
  }, [sessionId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);
  return { data, reload };
}
