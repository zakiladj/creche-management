import { useCallback, useEffect, useRef, useState } from "react";

import { listChildrenByClass } from "@/features/children/api/children-api";
import type { Child, ChildApiError } from "@/features/children/types/child";

interface UseClassChildrenResult {
  children: Child[];
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every child currently assigned to a class, for the Class
 * Detail page's "Enfants de la classe" section (Phase 10.3). Calls the
 * *existing* `listChildrenByClass` from the Children feature's own API
 * module directly — the same precedented cross-feature import
 * `useActiveTeachers`/`useTeachersLookup` already established for the
 * Employees feature, now used in the opposite direction. Never calls
 * `invoke()` directly.
 */
export function useClassChildren(classId: number | null): UseClassChildrenResult {
  const [children, setChildren] = useState<Child[]>([]);
  const [loading, setLoading] = useState(classId !== null);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (classId === null) {
      latestRequestId.current += 1;
      setChildren([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildrenByClass(classId)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setChildren(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[classes] list_children_by_class failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [classId, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { children, loading, error, reload };
}
