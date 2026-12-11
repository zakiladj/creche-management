import { useCallback, useState } from "react";

import { assignChildToClass as assignChildToClassRequest } from "../api/children-api";
import type { Child, ChildApiError } from "../types/child";

interface UseAssignChildToClassResult {
  assignChildToClass: (childId: number, classId: number) => Promise<Child>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `assignChildToClass` from the Children API
 * (Phase 10.3) — same shape as `useAddParentToChild`: local
 * `loading`/`error` state only, no navigation, no toast; the error is
 * re-thrown after being captured so a caller (`ClassSelector`) can
 * still `await`/`catch` it directly.
 */
export function useAssignChildToClass(): UseAssignChildToClassResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const assignChildToClass = useCallback(async (childId: number, classId: number): Promise<Child> => {
    setLoading(true);
    setError(null);

    try {
      const result = await assignChildToClassRequest(childId, classId);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[children] assign_child_to_class failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { assignChildToClass, loading, error };
}
