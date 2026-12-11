import { useCallback, useEffect, useRef, useState } from "react";

import { getExpenseBreakdown } from "@/features/finance/api/expenses-api";
import type { ExpenseBreakdownParams, ExpenseCategoryBucket } from "@/features/finance/types/expense";

interface UseExpenseBreakdownResult {
  buckets: ExpenseCategoryBucket[] | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/** "Charges par catégorie" for a period — aggregated in SQLite (rule 110), a small bucket list. Skipped (`enabled: false`) when the active filters cannot apply to charges. */
export function useExpenseBreakdown(params: ExpenseBreakdownParams, enabled: boolean): UseExpenseBreakdownResult {
  const [buckets, setBuckets] = useState<ExpenseCategoryBucket[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (!enabled) {
      setLoading(false);
      return;
    }
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getExpenseBreakdown(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setBuckets(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[reports] get_expense_breakdown_command failed:", err);
        setError("Impossible de charger la répartition des charges.");
        setLoading(false);
      });
  }, [params, enabled, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { buckets, loading, error, reload };
}
