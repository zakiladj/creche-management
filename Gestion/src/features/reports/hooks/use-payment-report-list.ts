import { useCallback, useEffect, useRef, useState } from "react";

import { listPaymentReport } from "../api/subscription-payment-reports-api";
import type { PagedResult, PaymentReportListInput, PaymentReportRow, ReportApiError } from "../types/subscription-payment-report";

interface UsePaymentReportListResult {
  data: PagedResult<PaymentReportRow> | null;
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

/** Fetches one page of payment report rows for `params`. */
export function usePaymentReportList(params: PaymentReportListInput): UsePaymentReportListResult {
  const [data, setData] = useState<PagedResult<PaymentReportRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listPaymentReport(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_payment_report_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
