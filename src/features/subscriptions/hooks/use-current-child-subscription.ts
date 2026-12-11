import { useCallback, useEffect, useRef, useState } from "react";

import { getCurrentChildSubscription } from "../api/subscriptions-api";
import type { ChildSubscription, SubscriptionApiError } from "../types/subscription";

interface UseCurrentChildSubscriptionResult {
  subscription: ChildSubscription | null;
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
 * Fetches a child's current (most recently started) subscription for
 * the Child Detail page's "Abonnement" section — `subscription: null`
 * ("Aucun abonnement") is a normal, expected result, not an error, the
 * same convention `useChild`/`useClass` already use for their own
 * nullable relationships.
 */
export function useCurrentChildSubscription(childId: number): UseCurrentChildSubscriptionResult {
  const [subscription, setSubscription] = useState<ChildSubscription | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getCurrentChildSubscription(childId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSubscription(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] get_current_child_subscription_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [childId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { subscription, loading, error, reload };
}
