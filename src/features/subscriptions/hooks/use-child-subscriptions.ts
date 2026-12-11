import { useCallback, useEffect, useRef, useState } from "react";

import { listChildSubscriptions } from "../api/subscriptions-api";
import type { ChildSubscription, SubscriptionApiError } from "../types/subscription";

interface UseChildSubscriptionsResult {
  subscriptions: ChildSubscription[];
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
 * Fetches a child's full subscription history (Phase 10.4.1's
 * "Historique abonnement" section), most recently started first — the
 * repository's own ordering (`list_child_subscriptions_command`, built
 * in Phase 10.4 with no consumer until now). An empty list (never
 * subscribed) is a normal result, not an error.
 */
export function useChildSubscriptions(childId: number): UseChildSubscriptionsResult {
  const [subscriptions, setSubscriptions] = useState<ChildSubscription[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildSubscriptions(childId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSubscriptions(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] list_child_subscriptions_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [childId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { subscriptions, loading, error, reload };
}
