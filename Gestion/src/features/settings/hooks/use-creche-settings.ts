import { useCallback, useEffect, useRef, useState } from "react";

import { getCrecheSettings } from "../api/creche-settings-api";
import type { CrecheSettings, CrecheSettingsApiError } from "../types/creche-settings";

interface UseCrecheSettingsResult {
  settings: CrecheSettings | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<CrecheSettingsApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches the singleton crèche settings row — `settings: null` ("Aucune
 * information enregistrée") is a normal, expected result before the
 * administrator has ever saved anything, not an error, the same
 * convention `useCurrentChildSubscription` already uses for its own
 * nullable relationship.
 */
export function useCrecheSettings(): UseCrecheSettingsResult {
  const [settings, setSettings] = useState<CrecheSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getCrecheSettings()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setSettings(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[settings] get_creche_settings_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { settings, loading, error, reload };
}
