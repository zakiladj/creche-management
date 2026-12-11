import { useCallback, useEffect, useRef, useState } from "react";

import { getParentDocuments } from "../api/parent-documents-api";
import type { ParentApiError } from "../types/parent";
import type { ParentDocument } from "../types/parent-document";

interface UseParentDocumentsResult {
  documents: ParentDocument[];
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ParentApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every document belonging to one parent — same race-safe shape
 * as `useParents`/`useParent`. Pass `null` for `parentId` when none is
 * known yet (mirrors `useParent`'s "enabled only when id exists"
 * convention from Step 9.6.2): the hook then skips the fetch entirely.
 *
 * Not yet consumed anywhere in the UI (`ParentDetailPage`'s "Documents"
 * section is still a placeholder as of Step 9.6.5) — this is foundation
 * for a later step, the same way every Parents-module repository/service
 * existed before its first consumer did.
 */
export function useParentDocuments(parentId: number | null): UseParentDocumentsResult {
  const [documents, setDocuments] = useState<ParentDocument[]>([]);
  const [loading, setLoading] = useState(parentId !== null);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (parentId === null) {
      latestRequestId.current += 1;
      setDocuments([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getParentDocuments(parentId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setDocuments(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[parents] get_parent_documents_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [parentId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { documents, loading, error, reload };
}
