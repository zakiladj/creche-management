import { invoke } from "@tauri-apps/api/core";

import type {
  FinancialCategory,
  FinancialStatistics,
  FinancialTransactionRow,
  FinancialTransactionsListParams,
  PagedResult,
  RegisterSubscriptionPaymentInput,
  SubscriptionPaymentResult,
} from "../types/finance";

/**
 * Centralized Tauri bridge for the Finance feature (Phase 10.7). UI
 * components must never call `invoke()` directly — they go through
 * functions here instead, so the IPC contract (command name, argument
 * shape) lives in one place. Mirrors `subscriptions-api.ts` exactly.
 */
export function registerSubscriptionPayment(
  input: RegisterSubscriptionPaymentInput,
): Promise<SubscriptionPaymentResult> {
  return invoke<SubscriptionPaymentResult>("register_subscription_payment_command", { input });
}

export function listFinancialTransactions(
  params: FinancialTransactionsListParams,
): Promise<PagedResult<FinancialTransactionRow>> {
  return invoke<PagedResult<FinancialTransactionRow>>("list_financial_transactions_command", { input: params });
}

export function listFinancialCategories(): Promise<FinancialCategory[]> {
  return invoke<FinancialCategory[]>("list_financial_categories_command");
}

export function getFinancialStatistics(): Promise<FinancialStatistics> {
  return invoke<FinancialStatistics>("get_financial_statistics_command");
}
