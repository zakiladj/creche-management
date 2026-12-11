import { useCallback, useEffect, useRef, useState } from "react";

import { listChildren } from "@/features/children/api/children-api";
import type { Child, ChildApiError } from "@/features/children/types/child";

const RECENT_REGISTRATIONS_LIMIT = 5;

interface UseRecentRegistrationsResult {
  children: Child[];
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches the most recently enrolled active children for the Dashboard's
 * "Dernières inscriptions" and "Activité récente" sections — both are fed
 * by this single call (one IPC round-trip, not two) since they present
 * the same real underlying data two different ways. Reuses the existing
 * `list_children` command (already supports the `status`/`sort_by`
 * filters this needs) via the Children feature's own `listChildren`
 * instead of introducing a new backend command.
 */
export function useRecentRegistrations(): UseRecentRegistrationsResult {
  const [children, setChildren] = useState<Child[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildren({
      page: 1,
      page_size: RECENT_REGISTRATIONS_LIMIT,
      status: "ACTIVE",
      sort_by: "enrollment_date",
      sort_direction: "desc",
    })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setChildren(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[dashboard] list_children (recent registrations) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { children, loading, error, reload };
}
