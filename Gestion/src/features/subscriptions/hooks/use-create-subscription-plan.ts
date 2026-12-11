import { useCallback, useState } from "react";

import { createSubscriptionPlan as createSubscriptionPlanRequest } from "../api/subscriptions-api";
import type { CreateSubscriptionPlanInput, SubscriptionApiError, SubscriptionPlan } from "../types/subscription";

interface UseCreateSubscriptionPlanResult {
  createSubscriptionPlan: (input: CreateSubscriptionPlanInput) => Promise<SubscriptionPlan>;
  loading: boolean;
  error: string | null;
  success: boolean;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<SubscriptionApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `createSubscriptionPlan` from the
 * Subscriptions API. Same shape as `useCreateClass`: local
 * `loading`/`error`/`success` state only, no navigation, no toast; the
 * error is re-thrown after being captured so a caller can still
 * `await`/`catch` it directly.
 */
export function useCreateSubscriptionPlan(): UseCreateSubscriptionPlanResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const createSubscriptionPlan = useCallback(async (input: CreateSubscriptionPlanInput): Promise<SubscriptionPlan> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await createSubscriptionPlanRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[subscriptions] create_subscription_plan_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createSubscriptionPlan, loading, error, success };
}
