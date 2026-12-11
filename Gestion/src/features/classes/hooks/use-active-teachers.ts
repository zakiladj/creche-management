import { useEffect, useRef, useState } from "react";

import { listEmployees } from "@/features/employees/api/employees-api";
import type { Employee, EmployeeApiError } from "@/features/employees/types/employee";

/**
 * A daycare's teaching staff is small enough that a single page
 * comfortably covers every active teacher for a dropdown — no
 * dropdown-side pagination is needed. If that assumption ever breaks,
 * this is the one constant to raise (or replace with real pagination).
 */
const MAX_ACTIVE_TEACHERS = 100;

interface UseActiveTeachersResult {
  teachers: Employee[];
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<EmployeeApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every employee eligible to be a class's responsible teacher
 * — `employee_type: "TEACHER"` and `status: "ACTIVE"` — for the
 * `ClassForm`'s teacher dropdown. Calls the *existing*,
 * already-generic `listEmployees` from the Employees feature's own
 * API module directly (a deliberate, precedented cross-feature import
 * — the same reasoning `ChildParent`'s `AddParentDialog` already
 * established when the Children feature started consuming the Parents
 * feature's API: one feature owns an entity's read/write API, another
 * is free to consume it, rather than duplicating the IPC call here).
 * Never calls `invoke()` directly.
 */
export function useActiveTeachers(): UseActiveTeachersResult {
  const [teachers, setTeachers] = useState<Employee[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listEmployees({
      employee_type: "TEACHER",
      status: "ACTIVE",
      page: 1,
      page_size: MAX_ACTIVE_TEACHERS,
      sort_by: "last_name",
      sort_direction: "asc",
    })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setTeachers(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[classes] list_employees_command (active teachers) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = () => setReloadToken((token) => token + 1);

  return { teachers, loading, error, reload };
}
