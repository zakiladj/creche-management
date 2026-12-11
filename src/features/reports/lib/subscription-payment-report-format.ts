import type { ChildSubscriptionStatus } from "@/features/subscriptions/types/subscription";

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from every other feature's own `formatDateFr` — same
 * deliberate tradeoff already made repeatedly in this project.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/**
 * French thousands-grouped price formatting with a "DA" (Algerian
 * Dinar) suffix — duplicated from `subscription-format.ts`/
 * `finance-format.ts`'s own `formatPriceFr`, same convention.
 */
export function formatPriceFr(amount: number): string {
  return `${new Intl.NumberFormat("fr-FR").format(amount)} DA`;
}

/** Same French-label convention (rule 45/52) as every other status label in this project. */
export const SUBSCRIPTION_STATUS_LABELS: Record<ChildSubscriptionStatus, string> = {
  ACTIVE: "Actif",
  CANCELLED: "Annulé",
};

/** French placeholder for a field with nothing recorded — same wording this project already established for Phase 12.1. */
export const NOT_RECORDED_FR = "Non renseigné";
