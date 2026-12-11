import { useEffect, useRef, useState } from "react";

import { listClasses } from "@/features/classes/api/classes-api";
import type { ClassApiError, ClassWithStats } from "@/features/classes/types/class";

/** Duplicated from `attendance/hooks/use-classes-for-selection.ts`, same documented tradeoff every feature's own copy makes. */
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

/** Fetches every class for the Reports feature's own "Classe" dropdowns (Daily/Class/Period views). Calls the *existing* `listClasses` from the Classes feature's own API module directly — the same precedented cross-feature import. */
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
        console.error("[reports] list_classes_command (class selection) failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, []);

  return { classes, loading, error };
}
