import { useEffect, useRef, useState } from "react";

import { listChildrenByClass } from "@/features/children/api/children-api";
import type { Child, ChildApiError } from "@/features/children/types/child";

interface UseClassRosterResult {
  roster: Child[];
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
 * Every child eligible for attendance tracking in `classId` — calls
 * the *existing* `listChildrenByClass` from the Children feature's own
 * API module directly (no change to that feature, same precedented
 * cross-feature import `useClassesForSelection` already established),
 * then filters out ARCHIVED and INACTIVE children here, client-side
 * (this list is small and already fully loaded, not a rule-44
 * violation — the same "small, bounded, non-paginated roster"
 * precedent `ClassDetailPage` already set). `classId: null` means "no
 * class selected yet" (nothing fetched).
 */
export function useClassRoster(classId: number | null): UseClassRosterResult {
  const [roster, setRoster] = useState<Child[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    if (classId === null) {
      setRoster([]);
      setLoading(false);
      setError(null);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listChildrenByClass(classId)
      .then((children) => {
        if (requestId !== latestRequestId.current) return;
        setRoster(children.filter((child) => child.status === "ACTIVE"));
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[attendance] list_children_by_class failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [classId]);

  return { roster, loading, error };
}
