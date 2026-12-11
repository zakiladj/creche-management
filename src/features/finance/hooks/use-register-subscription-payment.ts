import { useCallback, useState } from "react";

import { registerSubscriptionPayment as registerSubscriptionPaymentRequest } from "../api/finance-api";
import type { FinanceApiError, RegisterSubscriptionPaymentInput, SubscriptionPaymentResult } from "../types/finance";

interface UseRegisterSubscriptionPaymentResult {
  registerSubscriptionPayment: (input: RegisterSubscriptionPaymentInput) => Promise<SubscriptionPaymentResult>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<FinanceApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'enregistrer ce paiement.";
}

/**
 * Mutation hook wrapping `registerSubscriptionPayment` — same shape as
 * `useAssignSubscriptionToChild`: local `loading`/`error` state only,
 * no navigation, no toast; the error is re-thrown after being captured
 * so `CompletePaymentDialog` can still `await`/`catch` it directly.
 */
export function useRegisterSubscriptionPayment(): UseRegisterSubscriptionPaymentResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const registerSubscriptionPayment = useCallback(
    async (input: RegisterSubscriptionPaymentInput): Promise<SubscriptionPaymentResult> => {
      setLoading(true);
      setError(null);

      try {
        const result = await registerSubscriptionPaymentRequest(input);
        setLoading(false);
        return result;
      } catch (err: unknown) {
        console.error("[finance] register_subscription_payment_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
        throw err;
      }
    },
    [],
  );

  return { registerSubscriptionPayment, loading, error };
}
