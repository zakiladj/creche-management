import { useCallback, useEffect, useRef, useState } from "react";

import { getFinancialReportSummary } from "../api/financial-reports-api";
import type { FinancialReportFilterInput, FinancialReportSummary, ReportApiError } from "../types/financial-report";

interface UseFinancialReportSummaryResult {
  summary: FinancialReportSummary | null;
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

/** Fetches one `FinancialReportSummary` for `params` — backs the Finances report's own top-level stat cards. */
export function useFinancialReportSummary(params: FinancialReportFilterInput): UseFinancialReportSummaryResult {
  const [summary, setSummary] = useState<FinancialReportSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getFinancialReportSummary(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSummary(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_financial_report_summary_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { summary, loading, error, reload };
}
