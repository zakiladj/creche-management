import { useCallback, useEffect, useRef, useState } from "react";

import { listSubscriptionPlans } from "../api/subscriptions-api";
import type { PagedResult, SubscriptionApiError, SubscriptionPlan, SubscriptionPlansListParams } from "../types/subscription";

interface UseSubscriptionPlansResult {
  data: PagedResult<SubscriptionPlan> | null;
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
 * Fetches one page of subscription plans for `params` — same
 * race-safe shape as `useClasses`/`useEmployees`. Requests can overlap
 * (fast typing + debounce); only the response matching the most
 * recently issued request is applied.
 */
export function useSubscriptionPlans(params: SubscriptionPlansListParams): UseSubscriptionPlansResult {
  const [data, setData] = useState<PagedResult<SubscriptionPlan> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listSubscriptionPlans(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] list_subscription_plans_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
