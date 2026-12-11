import { invoke } from "@tauri-apps/api/core";

import type {
  PagedResult,
  PaymentReportFilterInput,
  PaymentReportListInput,
  PaymentReportRow,
  PaymentReportSummary,
  SubscriptionReportFilterInput,
  SubscriptionReportListInput,
  SubscriptionReportRow,
  SubscriptionReportSummary,
} from "../types/subscription-payment-report";

/**
 * Centralized Tauri bridge for the Subscription & Payment Reports
 * (Phase 12.2). UI components must never call `invoke()` directly —
 * they go through functions here instead. Mirrors `reports-api.ts`
 * (Phase 12.1). Every function here is read-only — none of them can
 * create, update, or delete a subscription or financial transaction.
 */
export function getSubscriptionReportSummary(input: SubscriptionReportFilterInput): Promise<SubscriptionReportSummary> {
  return invoke<SubscriptionReportSummary>("get_subscription_report_summary_command", { input });
}

export function listSubscriptionReport(input: SubscriptionReportListInput): Promise<PagedResult<SubscriptionReportRow>> {
  return invoke<PagedResult<SubscriptionReportRow>>("list_subscription_report_command", { input });
}

export function getPaymentReportSummary(input: PaymentReportFilterInput): Promise<PaymentReportSummary> {
  return invoke<PaymentReportSummary>("get_payment_report_summary_command", { input });
}

export function listPaymentReport(input: PaymentReportListInput): Promise<PagedResult<PaymentReportRow>> {
  return invoke<PagedResult<PaymentReportRow>>("list_payment_report_command", { input });
}
