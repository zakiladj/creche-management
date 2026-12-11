import { useCallback, useEffect, useRef, useState } from "react";

import { getRevenueByPaymentMethod } from "../api/financial-reports-api";
import type { FinancialReportFilterInput, PaymentMethodRevenueBucket, ReportApiError } from "../types/financial-report";

interface UseRevenueByPaymentMethodResult {
  buckets: PaymentMethodRevenueBucket[] | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ReportApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** Fetches the "Répartition des recettes" chart's payment-method buckets for `params`. */
export function useRevenueByPaymentMethod(params: FinancialReportFilterInput): UseRevenueByPaymentMethodResult {
  const [buckets, setBuckets] = useState<PaymentMethodRevenueBucket[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getRevenueByPaymentMethod(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setBuckets(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_revenue_by_payment_method_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { buckets, loading, error, reload };
}
