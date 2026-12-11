import { useCallback, useState } from "react";

import { removeParentFromChild as removeParentFromChildRequest } from "../api/child-parents-api";
import type { ParentApiError } from "../types/parent";

interface UseRemoveParentFromChildResult {
  removeParentFromChild: (childParentId: number) => Promise<void>;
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
 * Mutation hook wrapping `removeParentFromChild` from the Parents API
 * (Step 9.7.1's `child-parents-api.ts`, unchanged) — same shape as
 * `useAddParentToChild`: local `loading`/`error`/`success` state only,
 * no navigation, no toast; the error is re-thrown after being captured
 * so a caller (`DissociateParentDialog`, `ReplaceParentDialog`) can
 * still `await`/`catch` it directly. Only ever deletes one
 * `child_parents` row — never the `Parent`, the `Child`, or any
 * `ParentDocument` (see `child_parent_service::remove_parent_from_child`'s
 * own doc comment: this table's foreign keys only cascade *into* it,
 * never out of it).
 */
export function useRemoveParentFromChild(): UseRemoveParentFromChildResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const removeParentFromChild = useCallback(async (childParentId: number): Promise<void> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      await removeParentFromChildRequest(childParentId);
      setLoading(false);
      setSuccess(true);
    } catch (err: unknown) {
      console.error("[parents] remove_parent_from_child_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { removeParentFromChild, loading, error, success };
}
