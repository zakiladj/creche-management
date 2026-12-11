import { StatusBadge, type Status } from "@/components/status-badge";

import { NOTIFICATION_SEVERITY_LABELS } from "../lib/notification-format";
import type { NotificationSeverity } from "../types/notification";

/** Maps the 3 severities to this project's existing `StatusBadge` color convention — same shape as `PaymentStatusBadge`. */
const SEVERITY_CONFIG: Record<NotificationSeverity, { status: Status; label: string }> = {
  INFO: { status: "neutral", label: NOTIFICATION_SEVERITY_LABELS.INFO },
  WARNING: { status: "warning", label: NOTIFICATION_SEVERITY_LABELS.WARNING },
  CRITICAL: { status: "error", label: NOTIFICATION_SEVERITY_LABELS.CRITICAL },
};

export function SeverityBadge({ severity }: { severity: NotificationSeverity }) {
  const config = SEVERITY_CONFIG[severity];
  return <StatusBadge status={config.status} label={config.label} />;
}
