import { useCallback, useEffect, useRef, useState } from "react";

import { listFinancialTransactions } from "@/features/finance/api/finance-api";
import type {
  FinanceApiError,
  FinancialTransactionRow,
  PaymentMethod,
} from "@/features/finance/types/finance";

const MAX_PAYMENTS = 100;

export interface SubscriptionPaymentHistoryFilters {
  paymentMethod?: PaymentMethod;
  dateFrom?: string;
  dateTo?: string;
}

interface UseSubscriptionPaymentHistoryResult {
  payments: FinancialTransactionRow[];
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
 * Every payment ever registered against one specific child subscription
 * (Phase 10.7.2) — reuses the *existing* `listFinancialTransactions`
 * command wholesale (`source_type: "CHILD_SUBSCRIPTION", source_id:
 * childSubscriptionId`), never a second "get payments for this
 * subscription" command, per this phase's own "reuse existing queries"
 * instruction. A subscription's own payment count is small enough
 * (installments, not a general ledger) that no pagination UI is
 * exposed — one page of up to `MAX_PAYMENTS` covers any realistic
 * history. Pass `null` to skip the fetch entirely, the same
 * "skip while unknown" convention `useChildParents`/`useChildSubscription`
 * already use.
 */
export function useSubscriptionPaymentHistory(
  childSubscriptionId: number | null,
  filters: SubscriptionPaymentHistoryFilters = {},
): UseSubscriptionPaymentHistoryResult {
  const { paymentMethod, dateFrom, dateTo } = filters;
  const [payments, setPayments] = useState<FinancialTransactionRow[]>([]);
  const [loading, setLoading] = useState(childSubscriptionId !== null);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (childSubscriptionId === null) {
      latestRequestId.current += 1;
      setPayments([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listFinancialTransactions({
      source_type: "CHILD_SUBSCRIPTION",
      source_id: childSubscriptionId,
      payment_method: paymentMethod,
      date_from: dateFrom,
      date_to: dateTo,
      page: 1,
      page_size: MAX_PAYMENTS,
    })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setPayments(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[subscriptions] list_financial_transactions_command (payment history) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [childSubscriptionId, paymentMethod, dateFrom, dateTo, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { payments, loading, error, reload };
}
