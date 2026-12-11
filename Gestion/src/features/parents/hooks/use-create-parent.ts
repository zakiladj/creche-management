import { useCallback, useState } from "react";

import { createParent as createParentRequest } from "../api/parents-api";
import type { CreateParentInput, Parent, ParentApiError } from "../types/parent";

interface UseCreateParentResult {
  createParent: (input: CreateParentInput) => Promise<Parent>;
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
 * Mutation hook wrapping `createParent` from the Parents API. Holds only
 * its own `loading`/`error`/`success` state — no navigation, no toast, no
 * other UI logic, so it stays reusable by whatever future page or
 * component calls it. The rejected error is re-thrown after `error` is
 * set, so a caller can still `await`/`catch` it directly if it needs to
 * (e.g. to decide whether to stay on a form) while the hook's own state
 * remains available for display.
 */
export function useCreateParent(): UseCreateParentResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const createParent = useCallback(async (input: CreateParentInput): Promise<Parent> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await createParentRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[parents] create_parent_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createParent, loading, error, success };
}
