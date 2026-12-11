import { useCallback, useState } from "react";

import { updateBackupSettings as updateBackupSettingsRequest } from "../api/backup-api";
import type { BackupApiError, BackupSettings, UpdateBackupSettingsInput } from "../types/backup";

interface UseUpdateBackupSettingsResult {
  updateBackupSettings: (input: UpdateBackupSettingsInput) => Promise<BackupSettings>;
  loading: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<BackupApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** Mutation hook wrapping `updateBackupSettings` — same shape as `useSaveCrecheSettings`. */
export function useUpdateBackupSettings(): UseUpdateBackupSettingsResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const updateBackupSettings = useCallback(async (input: UpdateBackupSettingsInput): Promise<BackupSettings> => {
    setLoading(true);
    setError(null);
    try {
      const result = await updateBackupSettingsRequest(input);
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[backup] update_backup_settings_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { updateBackupSettings, loading, error };
}
