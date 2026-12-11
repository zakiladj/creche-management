import { useCallback, useState } from "react";

import { updateClass as updateClassRequest } from "../api/classes-api";
import type { ClassApiError, ClassWithStats, UpdateClassInput } from "../types/class";

interface UseUpdateClassResult {
  updateClass: (id: number, input: UpdateClassInput) => Promise<ClassWithStats>;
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
 * Mutation hook wrapping `updateClass` from the Classes API. Same shape
 * as `useUpdateEmployee`: local `loading`/`error`/`success` state only,
 * error re-thrown after being captured.
 */
export function useUpdateClass(): UseUpdateClassResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const updateClass = useCallback(async (id: number, input: UpdateClassInput): Promise<ClassWithStats> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await updateClassRequest(id, input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[classes] update_class_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { updateClass, loading, error, success };
}
