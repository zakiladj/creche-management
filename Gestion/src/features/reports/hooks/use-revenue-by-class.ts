import { useCallback, useEffect, useRef, useState } from "react";

import { getRevenueByClass } from "../api/financial-reports-api";
import type { ClassRevenueBucket, FinancialReportFilterInput, ReportApiError } from "../types/financial-report";

interface UseRevenueByClassResult {
  buckets: ClassRevenueBucket[] | null;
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

/** Fetches the optional "Recettes par classe" chart's buckets for `params`. */
export function useRevenueByClass(params: FinancialReportFilterInput): UseRevenueByClassResult {
  const [buckets, setBuckets] = useState<ClassRevenueBucket[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getRevenueByClass(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setBuckets(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_revenue_by_class_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { buckets, loading, error, reload };
}
