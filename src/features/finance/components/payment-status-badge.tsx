import { StatusBadge, type Status } from "@/components/status-badge";

import type { PaymentStatus } from "@/features/subscriptions/types/subscription";

import { PAYMENT_STATUS_LABELS } from "../lib/finance-format";

const STATUS_CONFIG: Record<PaymentStatus, { status: Status; label: string }> = {
  UNPAID: { status: "error", label: `🔴 ${PAYMENT_STATUS_LABELS.UNPAID}` },
  PARTIAL: { status: "warning", label: `🟠 ${PAYMENT_STATUS_LABELS.PARTIAL}` },
  PAID: { status: "success", label: `🟢 ${PAYMENT_STATUS_LABELS.PAID}` },
};

/** "Statut" badge for a subscription's payment progress (Phase 10.7) — reuses the shared `StatusBadge` component (rule 26), same convention as `SubscriptionStatusBadge` (Phase 10.6). */
export function PaymentStatusBadge({ status }: { status: PaymentStatus }) {
  const config = STATUS_CONFIG[status];
  return <StatusBadge status={config.status} label={config.label} />;
}
