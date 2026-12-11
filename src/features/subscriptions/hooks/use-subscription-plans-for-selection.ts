import { useEffect, useRef, useState } from "react";

import { listSubscriptionPlans } from "../api/subscriptions-api";
import type { SubscriptionApiError, SubscriptionPlan } from "../types/subscription";

/**
 * A daycare's number of subscription plans is small enough that a
 * single page comfortably covers all of them for a dropdown — same
 * assumption `useActiveTeachers`/`useClassesForSelection` already
 * document. Capped at 100, matching the backend's own
 * `subscription_plan_service::MAX_PAGE_SIZE` — see
 * `use-classes-for-selection.ts`'s own note on why a higher number
 * here would silently break (Phase 10.3.1's fix).
 */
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
 * Fetches every `status: "ACTIVE"` subscription plan for the "Ajouter
 * un abonnement" dialog's plan picker — only plans currently offered
 * are selectable for a *new* assignment (an `INACTIVE` plan can still
 * back an existing `child_subscriptions` row, just not a new one).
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

    listSubscriptionPlans({ status: "ACTIVE", page: 1, page_size: MAX_PLANS, sort_by: "title", sort_direction: "asc" })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setPlans(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] list_subscription_plans_command (selection) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, []);

  return { plans, loading, error };
}
