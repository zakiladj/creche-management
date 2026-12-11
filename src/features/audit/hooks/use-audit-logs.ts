import { useEffect, useRef, useState } from "react";

import { listAuditLogs } from "../api/audit-api";
import { toAuditErrorMessage } from "../lib/audit-format";
import type { AuditLog, ListAuditLogsInput, PagedResult } from "../types/audit";

interface UseAuditLogsResult {
  data: PagedResult<AuditLog> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/**
 * Fetches one page of audit log entries for `input` — every
 * filter/sort/pagination dimension is resolved entirely server-side
 * (rule 44); this hook never fetches "everything" and filters in
 * React. Manual refresh only (the `reload` the page's own "Actualiser"
 * button calls) — no polling, no background timer.
 *
 * Race safety: requests can overlap (fast filter changes), so only
 * the response matching the most recently issued request is applied
 * — the same `requestId` guard every other list hook in this project
 * uses.
 */
export function useAuditLogs(input: ListAuditLogsInput): UseAuditLogsResult {
  const [data, setData] = useState<PagedResult<AuditLog> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listAuditLogs(input)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[audit] list_audit_logs_command failed:", err);
        setError(toAuditErrorMessage(err));
        setLoading(false);
      });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [JSON.stringify(input), reloadToken]);

  function reload() {
    setReloadToken((token) => token + 1);
  }

  return { data, loading, error, reload };
}
