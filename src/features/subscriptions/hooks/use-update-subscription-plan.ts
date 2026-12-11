import { useCallback, useState } from "react";

import { updateSubscriptionPlan as updateSubscriptionPlanRequest } from "../api/subscriptions-api";
import type { SubscriptionApiError, SubscriptionPlan, UpdateSubscriptionPlanInput } from "../types/subscription";

interface UseUpdateSubscriptionPlanResult {
  updateSubscriptionPlan: (id: number, input: UpdateSubscriptionPlanInput) => Promise<SubscriptionPlan>;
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

/** Mutation hook wrapping `updateSubscriptionPlan` from the Subscriptions API. Same shape as `useUpdateClass`. */
export function useUpdateSubscriptionPlan(): UseUpdateSubscriptionPlanResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const updateSubscriptionPlan = useCallback(
    async (id: number, input: UpdateSubscriptionPlanInput): Promise<SubscriptionPlan> => {
      setLoading(true);
      setError(null);
      setSuccess(false);

      try {
        const result = await updateSubscriptionPlanRequest(id, input);
        setLoading(false);
        setSuccess(true);
        return result;
      } catch (err: unknown) {
        console.error("[subscriptions] update_subscription_plan_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
        throw err;
      }
    },
    [],
  );

  return { updateSubscriptionPlan, loading, error, success };
}
