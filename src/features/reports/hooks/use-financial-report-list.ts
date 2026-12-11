import { useCallback, useEffect, useRef, useState } from "react";

import { listFinancialReport } from "../api/financial-reports-api";
import type { FinancialReportListInput, FinancialReportRow, PagedResult, ReportApiError } from "../types/financial-report";

interface UseFinancialReportListResult {
  data: PagedResult<FinancialReportRow> | null;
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

/** Fetches one page of `FinancialReportRow`s for `params` — backs the Finances report's own paginated detail table. */
export function useFinancialReportList(params: FinancialReportListInput): UseFinancialReportListResult {
  const [data, setData] = useState<PagedResult<FinancialReportRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listFinancialReport(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] list_financial_report_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
