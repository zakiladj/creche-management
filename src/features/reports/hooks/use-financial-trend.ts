import { useCallback, useEffect, useRef, useState } from "react";

import { getFinancialTrend } from "../api/financial-reports-api";
import type { FinancialReportFilterInput, FinancialTrendResult, ReportApiError } from "../types/financial-report";

interface UseFinancialTrendResult {
  trend: FinancialTrendResult | null;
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

/**
 * Fetches the "Évolution financière" trend chart's already-bucketed
 * series for `params` — `date_from`/`date_to` are required by the
 * backend (see `financial_report_service::require_date_range`), so
 * callers must always resolve a concrete period first
 * (`period-presets.ts::resolvePeriodPreset`).
 */
export function useFinancialTrend(params: FinancialReportFilterInput): UseFinancialTrendResult {
  const [trend, setTrend] = useState<FinancialTrendResult | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getFinancialTrend(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setTrend(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_financial_trend_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { trend, loading, error, reload };
}
