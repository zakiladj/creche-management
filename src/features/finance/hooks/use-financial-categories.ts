import { useEffect, useState } from "react";

import { listFinancialCategories } from "../api/finance-api";
import type { FinancialCategory } from "../types/finance";

interface UseFinancialCategoriesResult {
  categories: FinancialCategory[];
  loading: boolean;
}

/** Fetches every seeded financial category, for the "Catégorie" filter dropdown on the Financial Transactions page — a small, fixed lookup list, fetched once. */
export function useFinancialCategories(): UseFinancialCategoriesResult {
  const [categories, setCategories] = useState<FinancialCategory[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;

    listFinancialCategories()
      .then((result) => {
        if (cancelled) return;
        setCategories(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        console.error("[finance] list_financial_categories_command failed:", err);
        setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return { categories, loading };
}
