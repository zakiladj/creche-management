import { useEffect, useRef, useState } from "react";

import { listSubscriptionPlans } from "@/features/subscriptions/api/subscriptions-api";
import type { SubscriptionApiError, SubscriptionPlan } from "@/features/subscriptions/types/subscription";

/** A daycare's number of subscription plans is small enough that a single page comfortably covers all of them for a dropdown. */
const MAX_PLANS = 100;

interface UseSubscriptionPlansForSelectionResult {
  plans: SubscriptionPlan[];
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every subscription plan for the Reports feature's own
 * "Formule d'abonnement" dropdowns. Calls the *existing*
 * `listSubscriptionPlans` from the Subscriptions feature's own API
 * module directly — the same precedented cross-feature import
 * `useClassesForSelection` already established.
 */
export function useSubscriptionPlansForSelection(): UseSubscriptionPlansForSelectionResult {
  const [plans, setPlans] = useState<SubscriptionPlan[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listSubscriptionPlans({ page: 1, page_size: MAX_PLANS, sort_by: "title", sort_direction: "asc" })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setPlans(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_subscription_plans_command (plan selection) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, []);

  return { plans, loading, error };
}
