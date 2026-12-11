import { useCallback, useEffect, useRef, useState } from "react";

import { getSubscriptionPlanById } from "../api/subscriptions-api";
import type { SubscriptionApiError, SubscriptionPlan } from "../types/subscription";

interface UseSubscriptionPlanResult {
  plan: SubscriptionPlan | null;
  loading: boolean;
  error: string | null;
  notFound: boolean;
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
 * Fetches a single subscription plan by id — same race-safe/`NotFound`
 * -aware shape as `useClass`/`useEmployee`. Named `plan` (not
 * `subscriptionPlan`) purely for readability at call sites.
 */
export function useSubscriptionPlan(id: number): UseSubscriptionPlanResult {
  const [plan, setPlan] = useState<SubscriptionPlan | null>(null);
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

    getSubscriptionPlanById(id)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setPlan(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] get_subscription_plan_by_id_command failed:", err);
        const apiError = err as Partial<SubscriptionApiError> | undefined;
        if (apiError?.kind === "NotFound") {
          setNotFound(true);
        } else {
          setError(toErrorMessage(err));
        }
        setLoading(false);
      });
  }, [id, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { plan, loading, error, notFound, reload };
}
