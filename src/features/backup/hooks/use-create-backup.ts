import { useCallback, useState } from "react";

import { createBackup as createBackupRequest } from "../api/backup-api";
import type { BackupApiError, BackupRun } from "../types/backup";

interface UseCreateBackupResult {
  createBackup: () => Promise<BackupRun>;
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

/** "Créer une sauvegarde maintenant" — a manual backup, awaited with a visible loading state (this is a potentially slow operation, never fired without feedback). */
export function useCreateBackup(): UseCreateBackupResult {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const createBackup = useCallback(async (): Promise<BackupRun> => {
    setLoading(true);
    setError(null);
    try {
      const result = await createBackupRequest();
      setLoading(false);
      return result;
    } catch (err: unknown) {
      console.error("[backup] create_backup_command failed:", err);
      setError(toErrorMessage(err));
      setLoading(false);
      throw err;
    }
  }, []);

  return { createBackup, loading, error };
}
