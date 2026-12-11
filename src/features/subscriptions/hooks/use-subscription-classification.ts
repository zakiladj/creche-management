import { useEffect, useRef, useState } from "react";

import { getSubscriptionClassification } from "../api/subscriptions-api";
import type { SubscriptionCreationKind } from "../types/subscription";

interface UseSubscriptionClassificationResult {
  classification: SubscriptionCreationKind | null;
  loading: boolean;
}

/**
 * Lazily fetches the backend-authoritative FIRST_SUBSCRIPTION/RENEWAL
 * classification for one specific `child_subscriptions` row (Phase
 * 16.4) — used by `SubscriptionRowDetailDialog` (the Subscription
 * Monitoring page's "Voir détail"), which only has that one row's own
 * record in hand, not the child's full history. Mirrors
 * `useChildSubscription`'s own "skip while unknown, one fetch per id"
 * shape; pass `null` to skip the fetch entirely. Not used by the
 * Child Profile's own "Voir détail" (`ChildSubscriptionSection` already
 * has the child's full history loaded and derives this client-side —
 * see `isFirstSubscriptionInHistory` in `subscription-format.ts` —
 * avoiding a redundant fetch there).
 */
export function useSubscriptionClassification(childSubscriptionId: number | null): UseSubscriptionClassificationResult {
  const [classification, setClassification] = useState<SubscriptionCreationKind | null>(null);
  const [loading, setLoading] = useState(childSubscriptionId !== null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    if (childSubscriptionId === null) {
      latestRequestId.current += 1;
      setClassification(null);
      setLoading(false);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);

    getSubscriptionClassification(childSubscriptionId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setClassification(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] get_subscription_classification_command failed:", err);
        setClassification(null);
        setLoading(false);
      });
  }, [childSubscriptionId]);

  return { classification, loading };
}
