import { useCallback, useEffect, useRef, useState } from "react";

import { getBackupStatus } from "../api/backup-api";
import type { BackupApiError, BackupStatus } from "../types/backup";

interface UseBackupStatusResult {
  status: BackupStatus | null;
  loading: boolean;
  error: string | null;
  reload: () => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<BackupApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * Fetches everything the "Sauvegarde et restauration" section needs
 * to render (configuration, latest run, next due date, history) in
 * one call — same "load once, refresh on mutation" shape every other
 * hook in this project already uses (rule 54); no polling.
 */
export function useBackupStatus(): UseBackupStatusResult {
  const [status, setStatus] = useState<BackupStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLoading(true);
    setError(null);

    getBackupStatus()
      .then((result) => {
        if (requestId !== latestRequestId.current) return;
        setStatus(result);
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[backup] get_backup_status_command failed:", err);
        setError(toErrorMessage(err));
        setLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { status, loading, error, reload };
}
