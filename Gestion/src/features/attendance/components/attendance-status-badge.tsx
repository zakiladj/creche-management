import { StatusBadge, type Status } from "@/components/status-badge";

import { STATUS_LABELS } from "../lib/attendance-format";
import type { AttendanceStatus } from "../types/attendance";

const STATUS_CONFIG: Record<AttendanceStatus, Status> = {
  PRESENT: "success",
  LATE: "warning",
  ABSENT: "error",
  EXCUSED: "neutral",
};

/** "Statut" badge for one attendance record — reuses the shared `StatusBadge` component (rule 26), same convention as `PaymentStatusBadge`/`SubscriptionStatusBadge`. */
export function AttendanceStatusBadge({ status }: { status: AttendanceStatus }) {
  return <StatusBadge status={STATUS_CONFIG[status]} label={STATUS_LABELS[status]} />;
}
