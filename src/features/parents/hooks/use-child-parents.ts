import { useCallback, useEffect, useRef, useState } from "react";

import { getChildParents } from "../api/child-parents-api";
import type { ChildParent } from "../types/child-parent";
import type { ParentApiError } from "../types/parent";

interface UseChildParentsResult {
  childParents: ChildParent[];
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
 * Fetches every parent/guardian relationship linked to one child — same
 * race-safe shape as `useParentDocuments`. Pass `null` for `childId` when
 * none is known yet: the hook then skips the fetch entirely. Lives in
 * the Parents feature (alongside `child_parent_commands.rs`'s other
 * frontend siblings, `parent-documents-api.ts`) even though its only
 * consumer as of Step 9.7.1 is `ChildDetailPage` in the Children
 * feature — the relationship itself is Parents-module domain, the same
 * reasoning that already put `parent_document_*` there.
 */
export function useChildParents(childId: number | null): UseChildParentsResult {
  const [childParents, setChildParents] = useState<ChildParent[]>([]);
  const [loading, setLoading] = useState(childId !== null);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (childId === null) {
      latestRequestId.current += 1;
      setChildParents([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getChildParents(childId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setChildParents(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[parents] get_child_parents_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [childId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { childParents, loading, error, reload };
}
