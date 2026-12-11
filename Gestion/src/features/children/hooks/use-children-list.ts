import { useCallback, useEffect, useRef, useState } from "react";

import { listChildren } from "../api/children-api";
import { toErrorMessage } from "../lib/child-errors";
import type { Child, ChildrenListParams, PagedResult } from "../types/child";

interface UseChildrenListResult {
  data: PagedResult<Child> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/**
 * Fetches one page of children for `params`, safe to call again whenever
 * `params` changes (e.g. debounced search, filter, sort, page).
 *
 * Race safety: requests can overlap (fast typing + debounce), so only the
 * response matching the most recently issued request is applied — an
 * older, slower response arriving late is simply discarded.
 */
export function useChildrenList(params: ChildrenListParams): UseChildrenListResult {
  const [data, setData] = useState<PagedResult<Child> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildren(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[children] list_children failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
