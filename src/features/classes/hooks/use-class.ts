import { useCallback, useEffect, useRef, useState } from "react";

import { getClassById } from "../api/classes-api";
import type { ClassApiError, ClassWithStats } from "../types/class";

interface UseClassResult {
  classItem: ClassWithStats | null;
  loading: boolean;
  error: string | null;
  notFound: boolean;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ClassApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches a single class by id — same race-safe/NotFound-aware shape as
 * `useEmployee`. Pass `null` for `id` when none is known yet: the hook
 * then skips the fetch entirely instead of calling the backend with a
 * meaningless id. Named `classItem` (not `class`, a reserved word) —
 * same reasoning that keeps this readable in both the hook and its
 * consumers.
 */
export function useClass(id: number | null): UseClassResult {
  const [classItem, setClassItem] = useState<ClassWithStats | null>(null);
  const [loading, setLoading] = useState(id !== null);
  const [error, setError] = useState<string | null>(null);
  const [notFound, setNotFound] = useState(false);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    if (id === null) {
      latestRequestId.current += 1;
      setClassItem(null);
      setLoading(false);
      setError(null);
      setNotFound(false);
      return;
    }

    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);
    setNotFound(false);

    getClassById(id)
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setClassItem(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[classes] get_class_by_id_command failed:", err);
        const apiError = err as Partial<ClassApiError> | undefined;
        if (apiError?.kind === "NotFound") {
          setNotFound(true);
        } else {
          setError(toErrorMessage(err));
        }
        setLoading(false);
      });
  }, [id, reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { classItem, loading, error, notFound, reload };
}
