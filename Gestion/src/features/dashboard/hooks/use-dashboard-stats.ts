import { useCallback, useEffect, useRef, useState } from "react";

import { getDashboardStats } from "../api/dashboard-api";
import type { DashboardApiError, DashboardStats } from "../types/dashboard";

interface UseDashboardStatsResult {
  stats: DashboardStats | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<DashboardApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches the Dashboard's real aggregate counts. Race-safe the same way
 * `useChild`/`useChildrenList` are: a superseded in-flight request is
 * discarded when it resolves.
 */
export function useDashboardStats(): UseDashboardStatsResult {
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getDashboardStats()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setStats(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[dashboard] get_dashboard_stats failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { stats, loading, error, reload };
}
