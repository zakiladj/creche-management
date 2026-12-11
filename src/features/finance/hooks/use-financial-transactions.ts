import { useCallback, useEffect, useRef, useState } from "react";

import { listFinancialTransactions } from "../api/finance-api";
import type {
  FinanceApiError,
  FinancialTransactionRow,
  FinancialTransactionsListParams,
  PagedResult,
} from "../types/finance";

interface UseFinancialTransactionsResult {
  data: PagedResult<FinancialTransactionRow> | null;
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

/**
 * Fetches one page of financial transactions for `params` (Phase
 * 10.7) — same race-safe shape as `useChildSubscriptionsOverview`.
 */
export function useFinancialTransactions(params: FinancialTransactionsListParams): UseFinancialTransactionsResult {
  const [data, setData] = useState<PagedResult<FinancialTransactionRow> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listFinancialTransactions(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[finance] list_financial_transactions_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
