import { useCallback, useEffect, useRef, useState } from "react";

import { getParentById } from "../api/parents-api";
import type { Parent, ParentApiError } from "../types/parent";

interface UseParentResult {
  parent: Parent | null;
  loading: boolean;
  error: string | null;
  notFound: boolean;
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
 * Fetches a single parent by id — same race-safe/NotFound-aware shape as
 * `useChild`. Pass `null` for `id` when none is known yet (e.g. before a
 * route param resolves, or a future "create" flow with no parent to load
 * yet): the hook then skips the fetch entirely instead of calling the
 * backend with a meaningless id.
 */
export function useParent(id: number | null): UseParentResult {
  const [parent, setParent] = useState<Parent | null>(null);
  const [loading, setLoading] = useState(id !== null);
  const [error, setError] = useState<string | null>(null);
  const [notFound, setNotFound] = useState(false);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (id === null) {
      latestRequestId.current += 1;
      setParent(null);
      setLoading(false);
      setError(null);
      setNotFound(false);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);
    setNotFound(false);

    getParentById(id)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setParent(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[parents] get_parent_by_id_command failed:", err);
        const apiError = err as Partial<ParentApiError> | undefined;
        if (apiError?.kind === "NotFound") {
          setNotFound(true);
        } else {
          setError(toErrorMessage(err));
        }
        setLoading(false);
      });
  }, [id, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { parent, loading, error, notFound, reload };
}
