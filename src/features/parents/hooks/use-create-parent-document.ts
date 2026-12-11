import { useCallback, useState } from "react";

import { createParentDocument as createParentDocumentRequest } from "../api/parent-documents-api";
import type { ParentApiError } from "../types/parent";
import type { CreateParentDocumentInput, ParentDocument } from "../types/parent-document";

interface UseCreateParentDocumentResult {
  createParentDocument: (input: CreateParentDocumentInput) => Promise<ParentDocument>;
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
 * Mutation hook wrapping `createParentDocument` from the Parents API —
 * same shape as `useCreateParent`: local `loading`/`error`/`success`
 * state only, no UI logic, error re-thrown after being captured so a
 * caller can still `await`/`catch` it directly.
 */
export function useCreateParentDocument(): UseCreateParentDocumentResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const createParentDocument = useCallback(async (input: CreateParentDocumentInput): Promise<ParentDocument> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await createParentDocumentRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[parents] create_parent_document_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createParentDocument, loading, error, success };
}
