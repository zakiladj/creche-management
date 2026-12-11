import { StatusBadge, type Status } from "@/components/status-badge";

import { isSubscriptionExpired, isSubscriptionNearExpiry } from "../lib/subscription-format";
import type { SubscriptionOverviewStatus } from "../types/subscription";

/**
 * The Subscription Monitoring list's single source of truth for "which
 * of the three tiers is this subscription in right now" (Phase 10.6) —
 * built entirely on the existing `isSubscriptionExpired`/
 * `isSubscriptionNearExpiry` primitives, never a second, independently
 * -computed rule. Used both by `SubscriptionStatusBadge` below and by
 * the "Renouveler" row action's visibility check, so the two can never
 * disagree.
 */
export function subscriptionOverviewStatus(endDate: string): SubscriptionOverviewStatus {
  if (isSubscriptionExpired(endDate)) return "EXPIRED";
  if (isSubscriptionNearExpiry(endDate)) return "EXPIRING_SOON";
  return "ACTIVE";
}

const STATUS_CONFIG: Record<SubscriptionOverviewStatus, { status: Status; label: string }> = {
  ACTIVE: { status: "success", label: "🟢 Actif" },
  EXPIRING_SOON: { status: "warning", label: "🟠 Expire bientôt" },
  EXPIRED: { status: "error", label: "🔴 Expiré" },
};

/**
 * "Statut" column of the Subscription Monitoring table — reuses the
 * shared `StatusBadge` component (rule 26) rather than a one-off
 * styled span, with the exact three labels this phase's own spec
 * names.
 */
export function SubscriptionStatusBadge({ endDate }: { endDate: string }) {
  const config = STATUS_CONFIG[subscriptionOverviewStatus(endDate)];
  return <StatusBadge status={config.status} label={config.label} />;
}
