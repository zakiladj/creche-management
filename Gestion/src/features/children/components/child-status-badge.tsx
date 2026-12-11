import { StatusBadge } from "@/components/status-badge";
import { STATUS_LABELS } from "../lib/child-format";
import type { ChildStatus } from "../types/child";

const STATUS_BADGE_VARIANT: Record<ChildStatus, "success" | "warning" | "neutral"> = {
  ACTIVE: "success",
  INACTIVE: "warning",
  ARCHIVED: "neutral",
};

/** Shared between the children table and the Child Details page. */
export function ChildStatusBadge({ status }: { status: ChildStatus }) {
  return <StatusBadge status={STATUS_BADGE_VARIANT[status]} label={STATUS_LABELS[status]} />;
}
