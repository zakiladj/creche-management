import { useCallback, useState } from "react";

import { removeChildFromClass as removeChildFromClassRequest } from "../api/children-api";
import type { Child, ChildApiError } from "../types/child";

interface UseRemoveChildFromClassResult {
  removeChildFromClass: (childId: number) => Promise<Child>;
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
 * Mutation hook wrapping `removeChildFromClass` from the Children API
 * (Phase 10.3) — same shape as `useRemoveParentFromChild`: local
 * `loading`/`error` state only, no navigation, no toast; the error is
 * re-thrown after being captured so a caller (`RemoveClassDialog`) can
 * still `await`/`catch` it directly. Only ever clears the child's own
 * `class_id` — never touches the `Class` row or any other child.
 */
export function useRemoveChildFromClass(): UseRemoveChildFromClassResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const removeChildFromClass = useCallback(async (childId: number): Promise<Child> => {
    setLoading(true);
    setError(null);

    try {
      const result = await removeChildFromClassRequest(childId);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[children] remove_child_from_class failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { removeChildFromClass, loading, error };
}
