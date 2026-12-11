import { useCallback, useState } from "react";

import { restartApp, stageRestore, verifyBackupArchive } from "../api/backup-api";
import type { BackupApiError, BackupVerificationReport } from "../types/backup";

interface UseRestoreBackupResult {
  /** Step 1: read and hash-verify the picked archive, without extracting or changing anything. */
  verify: (archivePath: string) => Promise<BackupVerificationReport>;
  /** Step 2 (only after the user has explicitly confirmed): stage the already-verified archive for restoration. */
  stage: (archivePath: string) => Promise<void>;
  /** Step 3 (a separate, final, explicit click): relaunch the application so the staged restore activates. */
  restart: () => Promise<void>;
  verifying: boolean;
  staging: boolean;
  error: string | null;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<BackupApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/**
 * The three explicit, separately-confirmed steps of a restore (Phase
 * 17's own "restoration must be manual and explicitly confirmed" at
 * every stage) — never combined into one click. `verify` and `stage`
 * each surface their own error via the returned `error` state; the
 * caller (`RestoreBackupDialog`) decides what to show between steps.
 */
export function useRestoreBackup(): UseRestoreBackupResult {
  const [verifying, setVerifying] = useState(false);
  const [staging, setStaging] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const verify = useCallback(async (archivePath: string): Promise<BackupVerificationReport> => {
    setVerifying(true);
    setError(null);
    try {
      const report = await verifyBackupArchive(archivePath);
      setVerifying(false);
      return report;
    } catch (err: unknown) {
      console.error("[backup] verify_backup_archive_command failed:", err);
      setError(toErrorMessage(err));
      setVerifying(false);
      throw err;
    }
  }, []);

  const stage = useCallback(async (archivePath: string): Promise<void> => {
    setStaging(true);
    setError(null);
    try {
      await stageRestore(archivePath);
      setStaging(false);
    } catch (err: unknown) {
      console.error("[backup] stage_restore_command failed:", err);
      setError(toErrorMessage(err));
      setStaging(false);
      throw err;
    }
  }, []);

  const restart = useCallback(async (): Promise<void> => {
    try {
      await restartApp();
    } catch (err: unknown) {
      // A successful call never returns (the process restarts) — an
      // error here is a genuine failure to even begin restarting.
      console.error("[backup] restart_app_command failed:", err);
      setError(toErrorMessage(err));
      throw err;
    }
  }, []);

  return { verify, stage, restart, verifying, staging, error };
}
