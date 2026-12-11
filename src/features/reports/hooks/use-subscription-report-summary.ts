import { useCallback, useEffect, useRef, useState } from "react";

import { getSubscriptionReportSummary } from "../api/subscription-payment-reports-api";
import type { ReportApiError, SubscriptionReportFilterInput, SubscriptionReportSummary } from "../types/subscription-payment-report";

interface UseSubscriptionReportSummaryResult {
  summary: SubscriptionReportSummary | null;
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

/** Fetches one `SubscriptionReportSummary` for `params` — backs the Subscription Report's own top-level stat cards. */
export function useSubscriptionReportSummary(params: SubscriptionReportFilterInput): UseSubscriptionReportSummaryResult {
  const [summary, setSummary] = useState<SubscriptionReportSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getSubscriptionReportSummary(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSummary(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_subscription_report_summary_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { summary, loading, error, reload };
}
