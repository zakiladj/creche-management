import { useCallback, useEffect, useRef, useState } from "react";

import { listChildSubscriptionsOverview } from "../api/subscriptions-api";
import type {
  ChildSubscriptionOverviewRow,
  ChildSubscriptionsOverviewListParams,
  PagedResult,
  SubscriptionApiError,
} from "../types/subscription";

interface UseChildSubscriptionsOverviewResult {
  data: PagedResult<ChildSubscriptionOverviewRow> | null;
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
 * Fetches one page of the Subscription Monitoring list for `params`
 * (Phase 10.6) — same race-safe shape as `useSubscriptionPlans`.
 * Requests can overlap (fast typing + debounce, or several filters
 * changing together); only the response matching the most recently
 * issued request is applied.
 */
export function useChildSubscriptionsOverview(
  params: ChildSubscriptionsOverviewListParams,
): UseChildSubscriptionsOverviewResult {
  const [data, setData] = useState<PagedResult<ChildSubscriptionOverviewRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildSubscriptionsOverview(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] list_child_subscriptions_overview_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
