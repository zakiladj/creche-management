import type { PaymentMethod } from "@/features/finance/types/finance";

/**
 * Types mirroring the Rust backend exactly (see
 * src-tauri/src/models/subscription_plan.rs,
 * src-tauri/src/models/child_subscription.rs, and
 * src-tauri/src/services/{subscription_plan_service,child_subscription_service}.rs).
 * Field names are snake_case on purpose: the Rust structs have no
 * `#[serde(rename_all = "camelCase")]`, so the JSON crossing the IPC
 * boundary keeps the Rust field names as-is — same convention as
 * `types/class.ts`.
 *
 * Two separate concepts, never merged (Phase 10.4's own core design
 * rule): `SubscriptionPlan` is a reusable template (e.g. "Abonnement
 * Mensuel Standard"); `ChildSubscription` is one concrete assignment of
 * a child to a plan for one date range (e.g. "Ahmed is subscribed to
 * Mensuel Standard from 01/09/2026 to 30/09/2026").
 */

export type SubscriptionType = "MONTHLY" | "QUARTERLY" | "BIANNUAL" | "ANNUAL" | "OTHER";

export type SubscriptionPlanStatus = "ACTIVE" | "INACTIVE";

/**
 * Whether a plan represents a half-day or full-day attendance
 * schedule (Phase 11.1) — a distinct concept from `SubscriptionType`
 * above (the billing period, e.g. Mensuel/Trimestriel); neither field
 * was repurposed to mean the other. Read by the Attendance feature's
 * barcode scan to resolve its checkout threshold.
 */
export type DayType = "HALF_DAY" | "FULL_DAY";

export type ChildSubscriptionStatus = "ACTIVE" | "CANCELLED";

/**
 * A child subscription's payment progress (Phase 10.7) — distinct from
 * `ChildSubscriptionStatus` above (the lifecycle) and from the
 * purely-derived expiry status the Subscription Monitoring page
 * computes (Phase 10.6). Advanced only by
 * `registerSubscriptionPayment`, never set directly.
 */
export type PaymentStatus = "UNPAID" | "PARTIAL" | "PAID";

export interface SubscriptionPlan {
  id: number;
  title: string;
  subscription_type: SubscriptionType;
  duration_days: number;
  price: number;
  registration_fee: number | null;
  books_fee: number | null;
  description: string | null;
  status: SubscriptionPlanStatus;
  /** Half-day or full-day attendance schedule (Phase 11.1). */
  day_type: DayType;
  /** No user/auth system exists yet — always `null` today. */
  created_by: string | null;
  /** No user/auth system exists yet — always `null` today. */
  updated_by: string | null;
  /** RFC3339 UTC timestamp. */
  created_at: string;
  /** RFC3339 UTC timestamp. */
  updated_at: string;
}

export interface ChildSubscription {
  id: number;
  child_id: number;
  subscription_id: number;
  /** ISO-8601 date (YYYY-MM-DD). */
  start_date: string;
  /**
   * ISO-8601 date (YYYY-MM-DD) — always `start_date +
   * subscription_plan.duration_days`, computed by the backend. Never
   * sent as input anywhere in this feature.
   */
  end_date: string;
  /**
   * Nullable — this phase's "Ajouter un abonnement" dialog has no
   * input for it (Payments is out of scope this phase); stays `null`
   * until a future Payments module populates it.
   */
  /**
   * The historically-locked "Total final" (post-discount) amount
   * agreed at assignment/renewal time — **not** "how much has
   * actually been received in cash" (see `paid_amount` below for
   * that). Phase 10.7 deliberately did not rename this field: doing
   * so would have touched the protected discount calculation logic
   * for zero behavioral benefit.
   */
  amount_paid: number | null;
  status: ChildSubscriptionStatus;
  /**
   * Cumulative amount actually *received* toward `amount_paid` so far
   * (Phase 10.7) — `null` only when `amount_paid` itself is `null`.
   * Never hand-entered; only ever advanced by
   * `registerSubscriptionPayment`.
   */
  paid_amount: number | null;
  /** `amount_paid - paid_amount`, kept in sync by the same atomic payment operation. */
  remaining_amount: number | null;
  payment_status: PaymentStatus | null;
  created_by: string | null;
  updated_by: string | null;
  created_at: string;
  updated_at: string;
}

/** Generic paginated result, matching `PagedResult<T>` in models/mod.rs — kept self-contained per feature, same as every other feature's own copy. */
export interface PagedResult<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

/** Sort fields accepted by the backend whitelist (see `ALLOWED_SORT_COLUMNS` in `subscription_plan_repository.rs`). */
export type SubscriptionPlanSortField = "title" | "subscription_type" | "duration_days" | "price" | "created_at";

export type SortDirection = "asc" | "desc";

/** Matches `ListSubscriptionPlansInput` in subscription_plan_service.rs. */
export interface SubscriptionPlansListParams {
  page?: number;
  page_size?: number;
  search?: string;
  subscription_type?: SubscriptionType;
  status?: SubscriptionPlanStatus;
  sort_by?: SubscriptionPlanSortField;
  sort_direction?: SortDirection;
}

/** Matches the `AppError` shape serialized in src-tauri/src/error.rs. */
export interface SubscriptionApiError {
  kind: "Validation" | "NotFound" | "Database";
  message: string;
}

/**
 * Matches `CreateSubscriptionPlanInput` in subscription_plan_service.rs
 * exactly. `id`/`created_at`/`updated_at`/`created_by`/`updated_by` are
 * deliberately absent — the backend generates or owns all of them.
 */
export interface CreateSubscriptionPlanInput {
  title: string;
  subscription_type: SubscriptionType;
  duration_days: number;
  price: number;
  registration_fee?: number;
  books_fee?: number;
  description?: string;
  status?: SubscriptionPlanStatus;
  /** Required (Phase 11.1, "Type de journée *") — unlike `status`, this has no default. */
  day_type: DayType;
}

/** Matches `UpdateSubscriptionPlanInput` exactly — identical shape to `CreateSubscriptionPlanInput` except `status` is required (mirrors `UpdateEmployeeInput`/`UpdateClassInput`'s own asymmetry). */
export interface UpdateSubscriptionPlanInput {
  title: string;
  subscription_type: SubscriptionType;
  duration_days: number;
  price: number;
  registration_fee?: number;
  books_fee?: number;
  description?: string;
  status: SubscriptionPlanStatus;
  day_type: DayType;
}

/**
 * Matches `AssignSubscriptionInput` in child_subscription_service.rs
 * exactly. Deliberately has no `end_date` field — the backend always
 * computes it from the plan's `duration_days`, never accepts it as
 * input. `amount_paid` is "Total à payer" (the final agreed total
 * after discount, unchanged since Phase 10.4.1); `paid_now` (Phase
 * 10.7.1) is how much of that total is being paid right now — when
 * omitted or `0`, no payment is registered and the subscription starts
 * `UNPAID`, exactly the pre-10.7.1 behavior.
 */
export interface AssignSubscriptionInput {
  child_id: number;
  subscription_id: number;
  start_date: string;
  amount_paid?: number;
  paid_now?: number;
  /** How `paid_now` was paid. Only CASH moves the cash register. Omitted = recorded with no method. */
  payment_method?: PaymentMethod;
}

/**
 * One row of the Subscription Monitoring list (Phase 10.6), matching
 * `ChildSubscriptionOverviewRow` in models/child_subscription.rs
 * exactly — a read-only join projection, one row per child showing
 * their *current* subscription (never their full history; see
 * `useChildSubscriptions` for that). `child_photo_path` is deliberately
 * never rendered directly as an `<img src>` (rule 66) — the actual
 * preview is resolved through the existing child-scoped
 * `get_child_photo_preview` command instead.
 */
export interface ChildSubscriptionOverviewRow {
  child_subscription_id: number;
  child_id: number;
  child_first_name: string;
  child_last_name: string;
  child_photo_path: string | null;
  class_id: number | null;
  class_name: string | null;
  subscription_id: number;
  plan_title: string;
  subscription_type: SubscriptionType;
  /** ISO-8601 date (YYYY-MM-DD). */
  start_date: string;
  /** ISO-8601 date (YYYY-MM-DD). */
  end_date: string;
}

/**
 * The Subscription Monitoring list's own 3-tier status (Phase 10.6) —
 * distinct from `ChildSubscriptionStatus` (the stored `ACTIVE`/
 * `CANCELLED` lifecycle value): this is purely a *display* tier derived
 * from `end_date` vs. today (see `isSubscriptionExpired`/
 * `isSubscriptionNearExpiry` in `subscription-format.ts`), used both as
 * a client-side badge classification and as a server-side filter value
 * sent to `list_child_subscriptions_overview_command`.
 */
export type SubscriptionOverviewStatus = "ACTIVE" | "EXPIRING_SOON" | "EXPIRED";

/** Matches `ListChildSubscriptionsOverviewInput` in child_subscription_service.rs. */
export interface ChildSubscriptionsOverviewListParams {
  page?: number;
  page_size?: number;
  search?: string;
  class_id?: number;
  status?: SubscriptionOverviewStatus;
  start_date_from?: string;
  start_date_to?: string;
  end_date_from?: string;
  end_date_to?: string;
}

/** Matches `ChildSubscriptionOverviewStatistics` in models/child_subscription.rs exactly. */
export interface ChildSubscriptionOverviewStatistics {
  total: number;
  active: number;
  expiring_soon: number;
  expired: number;
}

/**
 * Whether a `ChildSubscription` row is a child's very first
 * subscription ever, or a later renewal (Phase 16.4) — matches
 * `SubscriptionCreationKind` in models/child_subscription.rs exactly.
 * Backend-authoritative, re-derived fresh on every request; never
 * computed or overridden on the frontend for anything that actually
 * charges a fee (see `getSubscriptionClassification` in
 * `subscriptions-api.ts`). Drives whether "Frais d'inscription"/"Frais
 * de livres" apply — never applicable to a `RENEWAL`.
 */
export type SubscriptionCreationKind = "FIRST_SUBSCRIPTION" | "RENEWAL";
