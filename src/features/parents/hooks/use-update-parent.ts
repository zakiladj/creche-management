import { useCallback, useState } from "react";

import { updateParent as updateParentRequest } from "../api/parents-api";
import type { Parent, ParentApiError, UpdateParentInput } from "../types/parent";

interface UseUpdateParentResult {
  updateParent: (id: number, input: UpdateParentInput) => Promise<Parent>;
  loading: boolean;
  error: string | null;
  success: boolean;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ParentApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `updateParent` from the Parents API. Same shape
 * as `useCreateParent`: local `loading`/`error`/`success` state only, no
 * UI logic, error re-thrown after being captured.
 */
export function useUpdateParent(): UseUpdateParentResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const updateParent = useCallback(async (id: number, input: UpdateParentInput): Promise<Parent> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await updateParentRequest(id, input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[parents] update_parent_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { updateParent, loading, error, success };
}
