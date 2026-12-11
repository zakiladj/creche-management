import { useCallback, useEffect, useRef, useState } from "react";

import { listExpenseCategories } from "../api/expenses-api";
import type { FinancialCategory } from "../types/finance";

interface UseExpenseCategoriesResult {
  categories: FinancialCategory[];
  loading: boolean;
  reload: () => void;
}

/** Every EXPENSE category (active and inactive) — small fixed lookup, fetched on mount and after a category mutation. */
export function useExpenseCategories(): UseExpenseCategoriesResult {
  const [categories, setCategories] = useState<FinancialCategory[]>([]);
  const [loading, setLoading] = useState(true);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    listExpenseCategories()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setCategories(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] list_expense_categories_command failed:", err);
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { categories, loading, reload };
}
