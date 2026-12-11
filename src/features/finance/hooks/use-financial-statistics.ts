import { useCallback, useEffect, useRef, useState } from "react";

import { getFinancialStatistics } from "../api/finance-api";
import type { FinanceApiError, FinancialStatistics } from "../types/finance";

interface UseFinancialStatisticsResult {
  statistics: FinancialStatistics | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<FinanceApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** Fetches the Financial Transactions page's Daily/Weekly/Monthly statistics header (Phase 10.7). */
export function useFinancialStatistics(): UseFinancialStatisticsResult {
  const [statistics, setStatistics] = useState<FinancialStatistics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getFinancialStatistics()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setStatistics(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] get_financial_statistics_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { statistics, loading, error, reload };
}
