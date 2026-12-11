import { useCallback, useState } from "react";

import { deleteSubscriptionPlan as deleteSubscriptionPlanRequest } from "../api/subscriptions-api";
import type { SubscriptionApiError } from "../types/subscription";

interface UseDeleteSubscriptionPlanResult {
  deleteSubscriptionPlan: (id: number) => Promise<void>;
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
 * Mutation hook wrapping `deleteSubscriptionPlan` from the
 * Subscriptions API — a hard delete, rejected by the backend
 * (`AppError::Database`) if any child has ever subscribed to this plan
 * (see migration 0009's own note on that foreign key). Same
 * local-state-only mutation-hook shape used throughout this project.
 */
export function useDeleteSubscriptionPlan(): UseDeleteSubscriptionPlanResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const deleteSubscriptionPlan = useCallback(async (id: number): Promise<void> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      await deleteSubscriptionPlanRequest(id);
      setLoading(false);
      setSuccess(true);
    } catch (err: unknown) {
      console.error("[subscriptions] delete_subscription_plan_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { deleteSubscriptionPlan, loading, error, success };
}
