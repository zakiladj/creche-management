import { useCallback, useEffect, useRef, useState } from "react";

import { getChildSubscriptionById } from "../api/subscriptions-api";
import type { ChildSubscription } from "../types/subscription";

interface UseChildSubscriptionResult {
  childSubscription: ChildSubscription | null;
  loading: boolean;
  reload: () => void;
}

/**
 * Lazily fetches one specific `child_subscriptions` row by its own id —
 * used by the Subscription Monitoring page (Phase 10.6) to load the
 * exact row behind a "Voir détail"/"Renouveler" row action only once
 * that action is actually invoked, rather than preloading every row's
 * full record up front (the list itself already carries everything the
 * table needs to display). Pass `null` to skip the fetch entirely — the
 * same "skip while unknown" convention `useChildParents` already uses.
 */
export function useChildSubscription(childSubscriptionId: number | null): UseChildSubscriptionResult {
  const [childSubscription, setChildSubscription] = useState<ChildSubscription | null>(null);
  const [loading, setLoading] = useState(childSubscriptionId !== null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (childSubscriptionId === null) {
      latestRequestId.current += 1;
      setChildSubscription(null);
      setLoading(false);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);

    getChildSubscriptionById(childSubscriptionId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setChildSubscription(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] get_child_subscription_by_id_command failed:", err);
        setChildSubscription(null);
        setLoading(false);
      });
  }, [childSubscriptionId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { childSubscription, loading, reload };
}
