import { useCallback, useEffect, useRef, useState } from "react";

import { getChild } from "../api/children-api";
import { toErrorMessage } from "../lib/child-errors";
import type { Child, ChildApiError } from "../types/child";

interface UseChildResult {
  child: Child | null;
  loading: boolean;
  error: string | null;
  notFound: boolean;
  reload: () => void;
}

/**
 * Fetches a single child by id — shared by the Child Details page and the
 * Edit page, both of which need the same `get_child` call. Race-safe the
 * same way `useChildrenList` is: an in-flight request superseded by a
 * newer one (e.g. `id` changing) is simply discarded when it resolves.
 */
export function useChild(id: number): UseChildResult {
  const [child, setChild] = useState<Child | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notFound, setNotFound] = useState(false);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);
    setNotFound(false);

    getChild(id)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setChild(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[children] get_child failed:", err);
        const apiError = err as Partial<ChildApiError> | undefined;
        if (apiError?.kind === "NotFound") {
          setNotFound(true);
        } else {
          setError(toErrorMessage(err));
        }
        setLoading(false);
      });
  }, [id, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { child, loading, error, notFound, reload };
}
