import { useCallback, useState } from "react";

import { updateEmployee as updateEmployeeRequest } from "../api/employees-api";
import type { Employee, EmployeeApiError, UpdateEmployeeInput } from "../types/employee";

interface UseUpdateEmployeeResult {
  updateEmployee: (id: number, input: UpdateEmployeeInput) => Promise<Employee>;
  loading: boolean;
  error: string | null;
  success: boolean;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<EmployeeApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `updateEmployee` from the Employees API. Same
 * shape as `useCreateEmployee`/`useUpdateParent`: local
 * `loading`/`error`/`success` state only, no UI logic, error re-thrown
 * after being captured.
 */
export function useUpdateEmployee(): UseUpdateEmployeeResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const updateEmployee = useCallback(async (id: number, input: UpdateEmployeeInput): Promise<Employee> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await updateEmployeeRequest(id, input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[employees] update_employee_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { updateEmployee, loading, error, success };
}
