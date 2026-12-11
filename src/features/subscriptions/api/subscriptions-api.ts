import { invoke } from "@tauri-apps/api/core";

import type {
  AssignSubscriptionInput,
  ChildSubscription,
  ChildSubscriptionOverviewRow,
  ChildSubscriptionOverviewStatistics,
  ChildSubscriptionsOverviewListParams,
  CreateSubscriptionPlanInput,
  PagedResult,
  SubscriptionCreationKind,
  SubscriptionPlan,
  SubscriptionPlansListParams,
  UpdateSubscriptionPlanInput,
} from "../types/subscription";

/**
 * Centralized Tauri bridge for the Subscriptions feature (Phase 10.4).
 * UI components must never call `invoke()` directly — they go through
 * functions here instead, so the IPC contract (command name, argument
 * shape) lives in one place. Mirrors `classes-api.ts`/`employees-api.ts`
 * exactly.
 */
export function listSubscriptionPlans(params: SubscriptionPlansListParams): Promise<PagedResult<SubscriptionPlan>> {
  return invoke<PagedResult<SubscriptionPlan>>("list_subscription_plans_command", { input: params });
}

export function createSubscriptionPlan(input: CreateSubscriptionPlanInput): Promise<SubscriptionPlan> {
  return invoke<SubscriptionPlan>("create_subscription_plan_command", { input });
}

/** Fetches a single subscription plan by id. Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getSubscriptionPlanById(id: number): Promise<SubscriptionPlan> {
  return invoke<SubscriptionPlan>("get_subscription_plan_by_id_command", { subscriptionPlanId: id });
}

export function updateSubscriptionPlan(id: number, input: UpdateSubscriptionPlanInput): Promise<SubscriptionPlan> {
  return invoke<SubscriptionPlan>("update_subscription_plan_command", { id, input });
}

/** A genuine hard delete — rejected by the backend if any child has ever subscribed to this plan. */
export function deleteSubscriptionPlan(id: number): Promise<void> {
  return invoke<void>("delete_subscription_plan_command", { id });
}

/**
 * Assigns a child to a subscription plan. `end_date` is never supplied
 * here — the backend always computes it from the plan's own
 * `duration_days`.
 */
export function assignSubscriptionToChild(input: AssignSubscriptionInput): Promise<ChildSubscription> {
  return invoke<ChildSubscription>("assign_subscription_to_child_command", { input });
}

/** Every subscription a child has ever had, most recently started first. */
export function listChildSubscriptions(childId: number): Promise<ChildSubscription[]> {
  return invoke<ChildSubscription[]>("list_child_subscriptions_command", { childId });
}

/** The child's current (most recently started) subscription, or `null` if they have never been subscribed to anything. */
export function getCurrentChildSubscription(childId: number): Promise<ChildSubscription | null> {
  return invoke<ChildSubscription | null>("get_current_child_subscription_command", { childId });
}

/** Fetches one specific child subscription by its own id (Phase 10.6). Rejects with `{ kind: "NotFound", ... }` if it does not exist. */
export function getChildSubscriptionById(childSubscriptionId: number): Promise<ChildSubscription> {
  return invoke<ChildSubscription>("get_child_subscription_by_id_command", { childSubscriptionId });
}

/**
 * Classifies one specific, already-existing child subscription as this
 * child's first subscription ever, or a later renewal (Phase 16.4) —
 * backend-authoritative, re-derived from `child_subscriptions` on
 * every call. Used only to decide which fee lines to *display*
 * ("Frais d'inscription"/"Frais de livres" never apply to a
 * `RENEWAL`); never sent back as input anywhere.
 */
export function getSubscriptionClassification(childSubscriptionId: number): Promise<SubscriptionCreationKind> {
  return invoke<SubscriptionCreationKind>("get_subscription_classification_command", { childSubscriptionId });
}

/**
 * The Subscription Monitoring list (Phase 10.6) — one row per child
 * showing their current subscription, across the whole crèche.
 * Search/filter/pagination all run server-side (rule 44).
 */
export function listChildSubscriptionsOverview(
  params: ChildSubscriptionsOverviewListParams,
): Promise<PagedResult<ChildSubscriptionOverviewRow>> {
  return invoke<PagedResult<ChildSubscriptionOverviewRow>>("list_child_subscriptions_overview_command", {
    input: params,
  });
}

/** Global counts backing the Subscription Monitoring page's statistics cards — never affected by the list's own filters. */
export function getChildSubscriptionsOverviewStatistics(): Promise<ChildSubscriptionOverviewStatistics> {
  return invoke<ChildSubscriptionOverviewStatistics>("get_child_subscriptions_overview_statistics_command");
}

/**
 * (Re)generates the "Reçu de paiement" PDF for one child subscription and
 * opens it with the OS's default PDF viewer — covers both "Voir"/"Ouvrir"
 * and "Imprimer" (printing happens in that viewer, the same established
 * convention `openChildAttestation`/`openChildCard` already use).
 */
export function openChildSubscriptionReceipt(childSubscriptionId: number): Promise<void> {
  return invoke<void>("open_child_subscription_receipt", { childSubscriptionId });
}

/** Regenerates the receipt PDF, then lets the user save a copy via a native Save As dialog. */
export function saveChildSubscriptionReceiptAs(childSubscriptionId: number): Promise<void> {
  return invoke<void>("save_child_subscription_receipt_as", { childSubscriptionId });
}
