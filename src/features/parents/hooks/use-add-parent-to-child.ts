import { useCallback, useState } from "react";

import { addParentToChild as addParentToChildRequest } from "../api/child-parents-api";
import type { AddParentToChildInput, ChildParent } from "../types/child-parent";
import type { ParentApiError } from "../types/parent";

interface UseAddParentToChildResult {
  addParentToChild: (input: AddParentToChildInput) => Promise<ChildParent>;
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
 * Mutation hook wrapping `addParentToChild` from the Parents API — same
 * shape as `useCreateParentDocument`: local `loading`/`error`/`success`
 * state only, no navigation, no toast; the error is re-thrown after
 * being captured so a caller (`NewParentPage`) can still `await`/`catch`
 * it directly.
 */
export function useAddParentToChild(): UseAddParentToChildResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const addParentToChild = useCallback(async (input: AddParentToChildInput): Promise<ChildParent> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await addParentToChildRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[parents] add_parent_to_child_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { addParentToChild, loading, error, success };
}
