import type { PaymentStatus } from "@/features/subscriptions/types/subscription";

import type { PaymentMethod, TransactionSourceType, TransactionType } from "../types/finance";

/** Visible enum labels are French; internal enum values stay English (rule 45/52). */
export const TRANSACTION_TYPE_LABELS: Record<TransactionType, string> = {
  REVENUE: "Revenu",
  EXPENSE: "Dépense",
};

/** Same French-label convention — this phase's own spec named these four options exactly. */
export const PAYMENT_METHOD_LABELS: Record<PaymentMethod, string> = {
  CASH: "Espèces",
  BANK_TRANSFER: "Virement",
  CARD: "Carte",
  OTHER: "Autre",
};

/** Same French-label convention, for the "Source" column when no source child could be resolved. */
export const SOURCE_TYPE_LABELS: Record<TransactionSourceType, string> = {
  CHILD_SUBSCRIPTION: "Abonnement enfant",
  EMPLOYEE_PAYMENT: "Paiement employé",
  OTHER: "Autre",
};

/**
 * A child subscription's payment progress (Phase 10.7) — `PaymentStatus`
 * itself is defined in the Subscriptions feature's own types (it lives
 * on `ChildSubscription`), but its French labels belong here alongside
 * every other payment-related label, the same cross-feature-type,
 * own-feature-label split `subscription-format.ts` already uses for
 * `ChildSubscriptionStatus`.
 */
export const PAYMENT_STATUS_LABELS: Record<PaymentStatus, string> = {
  UNPAID: "Non payé",
  PARTIAL: "Paiement partiel",
  PAID: "Payé",
};

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from `subscription-format.ts::formatDateFr` (that
 * feature's own file is off-limits to import across features) — same
 * deliberate tradeoff already made by every prior feature's own copy.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** Builds today's date as a local ISO string (`YYYY-MM-DD`) — never `toISOString()`, which reads UTC and can shift the date near midnight (same reasoning as every other feature's own `todayIsoDate`). */
export function todayIsoDate(): string {
  const now = new Date();
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/** French thousands-grouped price formatting with a "DA" (Algerian Dinar) suffix — same convention as `subscription-format.ts::formatPriceFr`. */
export function formatPriceFr(amount: number): string {
  return `${new Intl.NumberFormat("fr-FR").format(amount)} DA`;
}
