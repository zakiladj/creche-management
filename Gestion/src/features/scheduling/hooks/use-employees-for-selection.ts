import { useEffect, useRef, useState } from "react";

import { listEmployees } from "@/features/employees/api/employees-api";
import type { Employee, EmployeeApiError } from "@/features/employees/types/employee";

/**
 * A daycare's staff is small enough that a single page comfortably
 * covers every active employee for a dropdown — same assumption
 * `classes/hooks/use-active-teachers.ts` already makes for teachers.
 */
const MAX_ACTIVE_EMPLOYEES = 100;

interface UseEmployeesForSelectionResult {
  employees: Employee[];
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<EmployeeApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every `ACTIVE` employee — any `employee_type`, not only
 * `TEACHER`, unlike `use-active-teachers.ts` — for the "Responsable"
 * dropdown: a daycare activity may reasonably be run by any active
 * staff member, not only a teacher (this phase's own explicit "do not
 * introduce employee role assumptions unless existing domain supports
 * them" instruction). Calls the *existing*, already-generic
 * `listEmployees` from the Employees feature's own API module
 * directly — the same precedented cross-feature import
 * `use-active-teachers.ts` already established.
 */
export function useEmployeesForSelection(): UseEmployeesForSelectionResult {
  const [employees, setEmployees] = useState<Employee[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listEmployees({ status: "ACTIVE", page: 1, page_size: MAX_ACTIVE_EMPLOYEES, sort_by: "last_name", sort_direction: "asc" })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setEmployees(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[scheduling] list_employees_command (employee selection) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, []);

  return { employees, loading, error };
}
