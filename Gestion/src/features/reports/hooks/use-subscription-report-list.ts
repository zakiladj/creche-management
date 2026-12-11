import { useCallback, useEffect, useRef, useState } from "react";

import { listSubscriptionReport } from "../api/subscription-payment-reports-api";
import type { PagedResult, ReportApiError, SubscriptionReportListInput, SubscriptionReportRow } from "../types/subscription-payment-report";

interface UseSubscriptionReportListResult {
  data: PagedResult<SubscriptionReportRow> | null;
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

/** Fetches one page of subscription report rows for `params`. */
export function useSubscriptionReportList(params: SubscriptionReportListInput): UseSubscriptionReportListResult {
  const [data, setData] = useState<PagedResult<SubscriptionReportRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listSubscriptionReport(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_subscription_report_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
