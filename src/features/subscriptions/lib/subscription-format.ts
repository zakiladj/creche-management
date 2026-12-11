import type {
  ChildSubscription,
  ChildSubscriptionStatus,
  DayType,
  SubscriptionPlan,
  SubscriptionPlanStatus,
  SubscriptionType,
} from "../types/subscription";

/**
 * Visible enum labels are French; internal enum values stay English
 * (rule 45/52) — same `Record<EnumType, string>` pattern as
 * `EMPLOYEE_TYPE_LABELS`. The five values this phase's own spec named
 * as "options example" (Mensuel/Trimestriel/Semestriel/Annuel/Autre).
 */
export const SUBSCRIPTION_TYPE_LABELS: Record<SubscriptionType, string> = {
  MONTHLY: "Mensuel",
  QUARTERLY: "Trimestriel",
  BIANNUAL: "Semestriel",
  ANNUAL: "Annuel",
  OTHER: "Autre",
};

/** Same French-label convention as `SUBSCRIPTION_TYPE_LABELS` (rule 45/52). */
export const SUBSCRIPTION_PLAN_STATUS_LABELS: Record<SubscriptionPlanStatus, string> = {
  ACTIVE: "Actif",
  INACTIVE: "Inactif",
};

/** Same French-label convention (rule 45/52) — Phase 11.1's "Type de journée" field. */
export const DAY_TYPE_LABELS: Record<DayType, string> = {
  HALF_DAY: "Demi-journée",
  FULL_DAY: "Journée complète",
};

/** Same French-label convention, for a child's own subscription status (distinct from a plan's status). */
export const CHILD_SUBSCRIPTION_STATUS_LABELS: Record<ChildSubscriptionStatus, string> = {
  ACTIVE: "Actif",
  CANCELLED: "Annulé",
};

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from `child-format.ts::formatDateFr` (Children feature is
 * off-limits to import from) — same deliberate tradeoff already made
 * by `employee-format.ts`/`class-format.ts`'s own copies.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** Builds today's date as a local ISO string (`YYYY-MM-DD`) — never `toISOString()`, which reads UTC and can shift the date near midnight (same reasoning as `child-format.ts::todayIsoDate`). */
export function todayIsoDate(): string {
  const now = new Date();
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

/**
 * French thousands-grouped price formatting with a "DA" (Algerian
 * Dinar) suffix — this phase's own Child Detail Page spec literally
 * shows "Prix : 8000 DA", the first time this project has ever named
 * an explicit currency (every prior money field, e.g.
 * `employee-format.ts::formatSalaryFr`, deliberately omitted one for
 * lack of a spec'd convention). Deliberately not a shared/exported
 * app-wide constant — this is the one place a currency was ever
 * actually requested.
 */
export function formatPriceFr(amount: number): string {
  return `${new Intl.NumberFormat("fr-FR").format(amount)} DA`;
}

/**
 * Whether a subscription's date range has already elapsed — purely
 * *derived* from `end_date` vs. today (rule 47's "never store what can
 * be computed" applied here), computed fresh on every render, never
 * written back to the database. This is a display-only concept; the
 * backend's own `status` column only ever holds `ACTIVE`/`CANCELLED`
 * (see `ChildSubscription`'s own doc comment).
 */
export function isSubscriptionExpired(endDate: string): boolean {
  return endDate < todayIsoDate();
}

/**
 * A daycare-facing "renew soon" warning window (Phase 10.4.1) — not
 * expired yet, but ending within `NEAR_EXPIRY_DAYS`. Originally a
 * documented default of 7 days (no exact number had been specified by
 * the business requirement yet); Phase 10.6's Subscription Monitoring
 * page explicitly named an exact 5-day window for its own 🟠 "Expire
 * bientôt" tier, so this single shared constant was updated to match
 * rather than forking a second, differently-defined threshold — it now
 * governs both the Child Detail page's "Renouveler" visibility (via
 * `isSubscriptionNearExpiry` below) and the monitoring list's status
 * badge/statistics, exactly the "reuse existing calculation logic, do
 * not duplicate business rules" instruction that phase gave. Purely
 * derived, same as `isSubscriptionExpired` — never stored. This value
 * is also duplicated, of necessity, on the Rust side
 * (`child_subscription_repository`'s `SubscriptionOverviewStatusFilter`)
 * so the monitoring list's own search/filter can run server-side (rule
 * 44) — keep both in sync if this is ever revisited again.
 */
const NEAR_EXPIRY_DAYS = 5;

export function isSubscriptionNearExpiry(endDate: string): boolean {
  if (isSubscriptionExpired(endDate)) return false;
  const warningDate = addDaysToIsoDate(todayIsoDate(), NEAR_EXPIRY_DAYS);
  return endDate <= warningDate;
}

/**
 * Adds `days` to an ISO date using local-calendar arithmetic (never
 * `toISOString()`, which reads UTC and can shift near midnight — same
 * reasoning as `todayIsoDate()`). Used both for the "Ajouter un
 * abonnement" dialog's `end_date` *preview* (the persisted value
 * always comes back from the backend's own response, computed there
 * via SQLite's `date()`) and for defaulting a renewal's start date to
 * the day right after the expiring subscription's own `end_date`.
 */
export function addDaysToIsoDate(startIso: string, days: number): string {
  const [year, month, day] = startIso.split("-").map(Number);
  const date = new Date(year, month - 1, day);
  date.setDate(date.getDate() + days);
  const resultYear = date.getFullYear();
  const resultMonth = String(date.getMonth() + 1).padStart(2, "0");
  const resultDay = String(date.getDate()).padStart(2, "0");
  return `${resultYear}-${resultMonth}-${resultDay}`;
}

/**
 * Signed day count from today to `endDate` (Phase 10.4.2's "Remaining
 * days" field) — positive while still active, negative once elapsed.
 * Purely derived, computed fresh on every render, same as
 * `isSubscriptionExpired`/`isSubscriptionNearExpiry` — never stored.
 */
export function remainingDays(endDate: string): number {
  const [todayYear, todayMonth, todayDay] = todayIsoDate().split("-").map(Number);
  const [endYear, endMonth, endDay] = endDate.split("-").map(Number);
  const today = new Date(todayYear, todayMonth - 1, todayDay);
  const end = new Date(endYear, endMonth - 1, endDay);
  return Math.round((end.getTime() - today.getTime()) / (1000 * 60 * 60 * 24));
}

/**
 * A child subscription's display status: a purely computed "Expiré"
 * takes priority over the stored `status` (rule 47 — never stored, just
 * derived from `end_date` vs. today), except when the row was explicitly
 * cancelled — the one genuine stored lifecycle value. Shared by
 * `ChildSubscriptionSection`'s current-subscription card, the history
 * table, and `SubscriptionDetailDialog`, so this exact rule is never
 * duplicated across them.
 */
export function childSubscriptionStatusLabel(subscription: ChildSubscription): string {
  if (subscription.status === "CANCELLED") return CHILD_SUBSCRIPTION_STATUS_LABELS.CANCELLED;
  if (isSubscriptionExpired(subscription.end_date)) return "Expiré";
  return CHILD_SUBSCRIPTION_STATUS_LABELS.ACTIVE;
}

/**
 * Whether `subscriptionId` is the earliest (first-ever) subscription
 * in a *complete* history list for one child (Phase 16.4) — the same
 * backend-authoritative rule
 * `child_subscription_repository::is_first_subscription_for_child`
 * implements (no other row for this child has a smaller `id`),
 * evaluated here purely as a display computation over data the
 * backend already returned in full (`listChildSubscriptions` is
 * unpaginated per child, same convention as `isSubscriptionExpired`'s
 * own necessary Rust/TS duplication elsewhere in this file) — never a
 * second, independent source of truth. `history` must be the child's
 * *complete* subscription list, not a filtered/paginated subset, or
 * this will not match the backend's own answer.
 */
export function isFirstSubscriptionInHistory(history: ChildSubscription[], subscriptionId: number): boolean {
  if (history.length === 0) return true;
  const earliestId = Math.min(...history.map((subscription) => subscription.id));
  return subscriptionId === earliestId;
}

export interface SubscriptionFinancials {
  /**
   * `plan.price` alone for a renewal; `plan.price + plan.registration_fee
   * + plan.books_fee` for a child's first subscription ever (Phase
   * 16.4) — before any discount.
   */
  subtotal: number;
  /**
   * `null` when this subscription predates Phase 10.4.1's discount
   * input (its own `amount_paid` was never recorded) — displayed as
   * "—", never fabricated from the plan's current price.
   */
  discount: number | null;
  /** The amount actually charged for this subscription ("Total final") — `child_subscriptions.amount_paid`, unchanged. */
  finalAmount: number | null;
  /**
   * Cumulative amount actually *received* so far (Phase 10.7 —
   * `child_subscriptions.paid_amount`, kept in sync by
   * `registerSubscriptionPayment`). Before Phase 10.7 this field
   * mirrored `finalAmount` exactly, since no partial-payment tracking
   * existed yet; that placeholder is gone now that real tracking does.
   */
  amountPaid: number | null;
  /** `finalAmount - amountPaid` (Phase 10.7 — `child_subscriptions.remaining_amount`), never independently recomputed here. */
  remainingAmount: number | null;
}

/**
 * The one shared implementation of "what did/does this subscription
 * cost" — used by `SubscriptionDetailDialog`'s Financial Information
 * section and (as a Rust-side, necessarily duplicated port, since PDF
 * generation runs entirely in Rust) the payment receipt PDF. Never
 * duplicated again on the frontend — this is the single source of
 * truth here (Phase 10.4.2's own "reuse existing calculation logic, do
 * not duplicate business rules" instruction, still honored: this
 * phase only replaced the `amountPaid`/`remainingAmount` placeholder
 * with the real tracked values below — `subtotal`/`discount`/
 * `finalAmount` are byte-for-byte the same computation as before).
 *
 * `subtotal` is always computed from the plan's *current* price/fees —
 * a plan's price can change after a subscription was assigned
 * (`update_subscription_plan`), so this is a known, disclosed
 * approximation for historical rows, not a bug: the one number that
 * *is* historically locked in is `finalAmount`
 * (`child_subscriptions.amount_paid`).
 *
 * `isFirstSubscription` (Phase 16.4) gates whether
 * `registration_fee`/`books_fee` are added to `subtotal` at all —
 * never applicable to a renewal. Callers must pass the
 * backend-resolved value (`isFirstSubscriptionInHistory` above, or
 * `getSubscriptionClassification`) — this function never decides the
 * classification itself, only applies it to the math, mirroring
 * `pdf_service::resolve_applicable_fees` on the Rust side exactly so
 * the "Voir détail" view and the printed receipt always agree for the
 * same row.
 */
export function computeSubscriptionFinancials(
  plan: SubscriptionPlan,
  subscription: ChildSubscription,
  isFirstSubscription: boolean,
): SubscriptionFinancials {
  const applicableRegistrationFee = isFirstSubscription ? plan.registration_fee ?? 0 : 0;
  const applicableBooksFee = isFirstSubscription ? plan.books_fee ?? 0 : 0;
  const subtotal = plan.price + applicableRegistrationFee + applicableBooksFee;
  const finalAmount = subscription.amount_paid;
  const discount = finalAmount !== null ? Math.max(subtotal - finalAmount, 0) : null;
  const amountPaid = subscription.paid_amount;
  const remainingAmount = subscription.remaining_amount;
  return { subtotal, discount, finalAmount, amountPaid, remainingAmount };
}
