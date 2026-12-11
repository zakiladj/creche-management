import { StatusBadge } from "@/components/status-badge";
import { EMPLOYEE_STATUS_LABELS } from "../lib/employee-format";
import type { EmployeeStatus } from "../types/employee";

const STATUS_BADGE_VARIANT: Record<EmployeeStatus, "success" | "warning"> = {
  ACTIVE: "success",
  INACTIVE: "warning",
};

/** Shared between `EmployeesTable` and `EmployeeDetailPage` — mirrors `ChildStatusBadge` exactly. */
export function EmployeeStatusBadge({ status }: { status: EmployeeStatus }) {
  return <StatusBadge status={STATUS_BADGE_VARIANT[status]} label={EMPLOYEE_STATUS_LABELS[status]} />;
}
