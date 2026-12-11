import { useEffect, useRef, useState } from "react";

import { listClasses } from "@/features/classes/api/classes-api";
import type { ClassApiError, ClassWithStats } from "@/features/classes/types/class";

/**
 * A daycare's number of classes is small enough that a single page
 * comfortably covers all of them for a dropdown — same assumption
 * `useActiveTeachers` already documents for teachers. Capped at 100,
 * not higher: `class_service::list_classes`'s own `MAX_PAGE_SIZE` is
 * 100 — requesting more than that is rejected with
 * `AppError::Validation("page_size must not exceed 100")`, which is
 * exactly what silently emptied this dropdown before this constant was
 * corrected (Phase 10.3.1).
 */
const MAX_CLASSES = 100;

interface UseClassesForSelectionResult {
  classes: ClassWithStats[];
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ClassApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches every class (with its computed capacity stats) for the
 * `ChildForm`'s "Classe" dropdown and `ClassSelector` (Phase 10.3).
 * Calls the *existing* `listClasses` from the Classes feature's own API
 * module directly — the same precedented cross-feature import
 * `useActiveTeachers`/`useTeachersLookup` already established when the
 * Classes feature started consuming the Employees feature's API. Never
 * calls `invoke()` directly.
 */
export function useClassesForSelection(): UseClassesForSelectionResult {
  const [classes, setClasses] = useState<ClassWithStats[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listClasses({ page: 1, page_size: MAX_CLASSES, sort_by: "name", sort_direction: "asc" })
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setClasses(result.items);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[children] list_classes_command (class selection) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, []);

  return { classes, loading, error };
}
