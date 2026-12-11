import { useCallback, useState } from "react";

import { assignSubscriptionToChild as assignSubscriptionToChildRequest } from "../api/subscriptions-api";
import type { AssignSubscriptionInput, ChildSubscription, SubscriptionApiError } from "../types/subscription";

interface UseAssignSubscriptionToChildResult {
  assignSubscriptionToChild: (input: AssignSubscriptionInput) => Promise<ChildSubscription>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'assigner cet abonnement.";
}

/**
 * Mutation hook wrapping `assignSubscriptionToChild` from the
 * Subscriptions API (Phase 10.4) — same shape as
 * `useAssignChildToClass`: local `loading`/`error` state only, no
 * navigation, no toast; the error is re-thrown after being captured so
 * a caller (`AssignSubscriptionDialog`) can still `await`/`catch` it
 * directly.
 */
export function useAssignSubscriptionToChild(): UseAssignSubscriptionToChildResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const assignSubscriptionToChild = useCallback(async (input: AssignSubscriptionInput): Promise<ChildSubscription> => {
    setLoading(true);
    setError(null);

    try {
      const result = await assignSubscriptionToChildRequest(input);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[subscriptions] assign_subscription_to_child_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { assignSubscriptionToChild, loading, error };
}
