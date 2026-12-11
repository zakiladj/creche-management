import { useCallback, useState } from "react";

import { createEmployee as createEmployeeRequest } from "../api/employees-api";
import type { CreateEmployeeInput, Employee, EmployeeApiError } from "../types/employee";

interface UseCreateEmployeeResult {
  createEmployee: (input: CreateEmployeeInput) => Promise<Employee>;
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
 * Mutation hook wrapping `createEmployee` from the Employees API. Same
 * shape as `useCreateParent`: local `loading`/`error`/`success` state
 * only, no navigation, no toast, no other UI logic. The rejected error
 * is re-thrown after `error` is set, so a caller can still
 * `await`/`catch` it directly.
 */
export function useCreateEmployee(): UseCreateEmployeeResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const createEmployee = useCallback(async (input: CreateEmployeeInput): Promise<Employee> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await createEmployeeRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[employees] create_employee_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createEmployee, loading, error, success };
}
