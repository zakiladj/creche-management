import { useCallback, useEffect, useRef, useState } from "react";

import { listClasses } from "../api/classes-api";
import type { ClassApiError, ClassesListParams, ClassWithStats, PagedResult } from "../types/class";

interface UseClassesResult {
  data: PagedResult<ClassWithStats> | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ClassApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches one page of classes for `params`, safe to call again whenever
 * `params` changes (e.g. debounced search, sort, page) — same shape as
 * `useEmployees`.
 *
 * Race safety: requests can overlap (fast typing + debounce), so only
 * the response matching the most recently issued request is applied —
 * an older, slower response arriving late is simply discarded.
 */
export function useClasses(params: ClassesListParams): UseClassesResult {
  const [data, setData] = useState<PagedResult<ClassWithStats> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listClasses(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[classes] list_classes_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
