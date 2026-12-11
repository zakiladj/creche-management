import { useCallback, useEffect, useRef, useState } from "react";

import { listParents } from "../api/parents-api";
import type { PagedResult, Parent, ParentApiError, ParentsListParams } from "../types/parent";

interface UseParentsResult {
  data: PagedResult<Parent> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ParentApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches one page of parents for `params`, safe to call again whenever
 * `params` changes (e.g. debounced search, filter, sort, page) — same
 * shape as `useChildrenList`.
 *
 * Race safety: requests can overlap (fast typing + debounce), so only the
 * response matching the most recently issued request is applied — an
 * older, slower response arriving late is simply discarded.
 */
export function useParents(params: ParentsListParams): UseParentsResult {
  const [data, setData] = useState<PagedResult<Parent> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listParents(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[parents] list_parents_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
