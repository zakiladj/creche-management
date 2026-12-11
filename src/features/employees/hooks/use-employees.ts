import { useCallback, useEffect, useRef, useState } from "react";

import { listEmployees } from "../api/employees-api";
import type { Employee, EmployeeApiError, EmployeesListParams, PagedResult } from "../types/employee";

interface UseEmployeesResult {
  data: PagedResult<Employee> | null;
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
 * Fetches one page of employees for `params`, safe to call again
 * whenever `params` changes (e.g. debounced search, sort, page) — same
 * shape as `useParents`.
 *
 * Race safety: requests can overlap (fast typing + debounce), so only
 * the response matching the most recently issued request is applied —
 * an older, slower response arriving late is simply discarded.
 */
export function useEmployees(params: EmployeesListParams): UseEmployeesResult {
  const [data, setData] = useState<PagedResult<Employee> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listEmployees(params)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[employees] list_employees_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [params, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
