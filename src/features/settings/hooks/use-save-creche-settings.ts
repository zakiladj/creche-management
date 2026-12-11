import { useCallback, useState } from "react";

import { saveCrecheSettings as saveCrecheSettingsRequest } from "../api/creche-settings-api";
import type { CrecheSettings, CrecheSettingsApiError, SaveCrecheSettingsInput } from "../types/creche-settings";

interface UseSaveCrecheSettingsResult {
  saveCrecheSettings: (input: SaveCrecheSettingsInput) => Promise<CrecheSettings>;
  loading: boolean;
  error: string | null;
  success: boolean;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<CrecheSettingsApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Mutation hook wrapping `saveCrecheSettings` from the Settings API.
 * Same shape as `useUpdateEmployee`: local `loading`/`error`/`success`
 * state only, no navigation, no toast; the error is re-thrown after
 * being captured so the caller can still `await`/`catch` it directly.
 * Covers both the very first save and every subsequent edit — this
 * singleton has no separate create/update hooks, unlike every other
 * entity in this project.
 */
export function useSaveCrecheSettings(): UseSaveCrecheSettingsResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const saveCrecheSettings = useCallback(async (input: SaveCrecheSettingsInput): Promise<CrecheSettings> => {
    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      const result = await saveCrecheSettingsRequest(input);
      setLoading(false);
      setSuccess(true);
      return result;
    } catch (err: unknown) {
      console.error("[settings] save_creche_settings_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { saveCrecheSettings, loading, error, success };
}
