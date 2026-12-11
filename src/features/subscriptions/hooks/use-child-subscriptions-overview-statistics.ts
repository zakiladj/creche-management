import { useCallback, useEffect, useRef, useState } from "react";

import { getChildSubscriptionsOverviewStatistics } from "../api/subscriptions-api";
import type { ChildSubscriptionOverviewStatistics, SubscriptionApiError } from "../types/subscription";

interface UseChildSubscriptionsOverviewStatisticsResult {
  statistics: ChildSubscriptionOverviewStatistics | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches the Subscription Monitoring page's global statistics cards
 * (Phase 10.6) — deliberately independent of the list's own
 * search/filter state (see `ChildSubscriptionOverviewStatistics`'s own
 * doc comment), so this hook takes no params at all.
 */
export function useChildSubscriptionsOverviewStatistics(): UseChildSubscriptionsOverviewStatisticsResult {
  const [statistics, setStatistics] = useState<ChildSubscriptionOverviewStatistics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getChildSubscriptionsOverviewStatistics()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setStatistics(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] get_child_subscriptions_overview_statistics_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { statistics, loading, error, reload };
}
