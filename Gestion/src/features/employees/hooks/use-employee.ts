import { useCallback, useEffect, useRef, useState } from "react";

import { getEmployeeById } from "../api/employees-api";
import type { Employee, EmployeeApiError } from "../types/employee";

interface UseEmployeeResult {
  employee: Employee | null;
  loading: boolean;
  error: string | null;
  notFound: boolean;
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
 * Fetches a single employee by id — same race-safe/NotFound-aware shape
 * as `useParent`. Pass `null` for `id` when none is known yet: the hook
 * then skips the fetch entirely instead of calling the backend with a
 * meaningless id.
 */
export function useEmployee(id: number | null): UseEmployeeResult {
  const [employee, setEmployee] = useState<Employee | null>(null);
  const [loading, setLoading] = useState(id !== null);
  const [error, setError] = useState<string | null>(null);
  const [notFound, setNotFound] = useState(false);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (id === null) {
      latestRequestId.current += 1;
      setEmployee(null);
      setLoading(false);
      setError(null);
      setNotFound(false);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);
    setNotFound(false);

    getEmployeeById(id)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setEmployee(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[employees] get_employee_by_id_command failed:", err);
        const apiError = err as Partial<EmployeeApiError> | undefined;
        if (apiError?.kind === "NotFound") {
          setNotFound(true);
        } else {
          setError(toErrorMessage(err));
        }
        setLoading(false);
      });
  }, [id, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { employee, loading, error, notFound, reload };
}
