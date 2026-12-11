import { useEffect, useState } from "react";

import { listSubscriptionPlans } from "../api/subscriptions-api";
import type { SubscriptionPlan } from "../types/subscription";

const MAX_PLANS = 100;

interface UseSubscriptionPlansLookupResult {
  plansById: Map<number, SubscriptionPlan>;
  loading: boolean;
}

/**
 * Fetches every subscription plan — `ACTIVE` *and* `INACTIVE` — for
 * display lookups only (e.g. the Child Detail page's "Abonnement"
 * section resolving a `child_subscription.subscription_id` to a
 * title). Deliberately **not** filtered to `status: "ACTIVE"` (unlike
 * `useSubscriptionPlansForSelection`, used for the *selectable*
 * dropdown when assigning a *new* subscription): a child subscribed to
 * a plan that has since been retired must still be able to show that
 * plan's name, the same reasoning `useTeachersLookup` already
 * documents relative to `useActiveTeachers`.
 */
export function useSubscriptionPlansLookup(): UseSubscriptionPlansLookupResult {
  const [plansById, setPlansById] = useState<Map<number, SubscriptionPlan>>(new Map());
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;

    listSubscriptionPlans({ page: 1, page_size: MAX_PLANS })
      .then((result) => {
        if (cancelled) return;
        setPlansById(new Map(result.items.map((plan) => [plan.id, plan])));
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        console.error("[subscriptions] list_subscription_plans_command (plans lookup) failed:", err);
        setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return { plansById, loading };
}
