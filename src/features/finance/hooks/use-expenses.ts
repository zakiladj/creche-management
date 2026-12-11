import { useCallback, useEffect, useRef, useState } from "react";

import { getExpenseSummary, listExpenses } from "../api/expenses-api";
import type { Expense, ExpenseSummary, ExpensesListParams } from "../types/expense";
import type { PagedResult } from "../types/finance";

interface UseExpensesResult {
  data: PagedResult<Expense> | null;
  summary: ExpenseSummary | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

/**
 * Fetches one page of charges plus the totals for the same filters, in
 * parallel, both computed database-side (rule 44). Race-safe like every
 * other list hook here: a superseded in-flight request is discarded. A
 * background `reload()` keeps the previous data on screen (never blanks
 * the page) — the lesson of the Restore lifecycle bug.
 */
export function useExpenses(params: ExpensesListParams): UseExpensesResult {
  const [data, setData] = useState<PagedResult<Expense> | null>(null);
  const [summary, setSummary] = useState<ExpenseSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    Promise.all([listExpenses(params), getExpenseSummary(params)])
      .then(([list, totals]) => {
        if (requestId !== latestRequestId.current) return;
        setData(list);
        setSummary(totals);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] list_expenses_command failed:", err);
        setError("Impossible de charger les charges.");
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, summary, loading, error, reload };
}
