import { invoke } from "@tauri-apps/api/core";

import type {
  ClassRevenueBucket,
  FinancialReportFilterInput,
  FinancialReportListInput,
  FinancialReportRow,
  FinancialReportSummary,
  FinancialTrendResult,
  PagedResult,
  PaymentMethodRevenueBucket,
} from "../types/financial-report";

/**
 * Centralized Tauri bridge for the Financial Analytics report (Phase
 * 12.3). UI components must never call `invoke()` directly — they go
 * through functions here instead, mirroring `subscription-payment-reports-api.ts`
 * (Phase 12.2). Every function here is read-only — none of them can
 * create, update, or delete a financial transaction.
 */
export function getFinancialReportSummary(input: FinancialReportFilterInput): Promise<FinancialReportSummary> {
  return invoke<FinancialReportSummary>("get_financial_report_summary_command", { input });
}

export function listFinancialReport(input: FinancialReportListInput): Promise<PagedResult<FinancialReportRow>> {
  return invoke<PagedResult<FinancialReportRow>>("list_financial_report_command", { input });
}

export function getFinancialTrend(input: FinancialReportFilterInput): Promise<FinancialTrendResult> {
  return invoke<FinancialTrendResult>("get_financial_trend_command", { input });
}

export function getRevenueByPaymentMethod(input: FinancialReportFilterInput): Promise<PaymentMethodRevenueBucket[]> {
  return invoke<PaymentMethodRevenueBucket[]>("get_revenue_by_payment_method_command", { input });
}

export function getRevenueByClass(input: FinancialReportFilterInput): Promise<ClassRevenueBucket[]> {
  return invoke<ClassRevenueBucket[]>("get_revenue_by_class_command", { input });
}
