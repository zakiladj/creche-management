import { useCallback, useEffect, useRef, useState } from "react";

import { listUsers } from "../api/users-api";
import type { UserApiError, UserWithPermissions } from "../types/user";

interface UseUsersResult {
  data: UserWithPermissions[] | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<UserApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** Fetches every user (Admin-only) — the list is always small, no pagination needed, same reasoning this project's own `financial_categories`/`creche_settings` reads already use for a small, bounded table. */
export function useUsers(): UseUsersResult {
  const [data, setData] = useState<UserWithPermissions[] | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    listUsers()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setData(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[users] list_users_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { data, loading, error, reload };
}
