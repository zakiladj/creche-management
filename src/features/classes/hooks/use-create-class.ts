import { useCallback, useState } from "react";

import { createClass as createClassRequest } from "../api/classes-api";
import type { ClassApiError, ClassWithStats, CreateClassInput } from "../types/class";

interface UseCreateClassResult {
  createClass: (input: CreateClassInput) => Promise<ClassWithStats>;
  loading: boolean;
  error: string | null;
  success: boolean;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ClassApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `createClass` from the Classes API. Same shape
 * as `useCreateEmployee`: local `loading`/`error`/`success` state only,
 * no navigation, no toast. The rejected error is re-thrown after
 * `error` is set, so a caller can still `await`/`catch` it directly —
 * this is how the responsible-teacher validation error (`AppError::Validation`
 * from `class_service::validate_teacher`) reaches the form.
 */
export function useCreateClass(): UseCreateClassResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const createClass = useCallback(async (input: CreateClassInput): Promise<ClassWithStats> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await createClassRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[classes] create_class_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createClass, loading, error, success };
}
