import type { BackupLocalStatus, BackupRunKind, BackupUsbStatus } from "../types/backup";

/** Same French-label convention as every other status enum in this project (rule 45/52). */
export const BACKUP_RUN_KIND_LABELS: Record<BackupRunKind, string> = {
  MANUAL: "Manuelle",
  SCHEDULED: "Automatique",
};

export const BACKUP_LOCAL_STATUS_LABELS: Record<BackupLocalStatus, string> = {
  RUNNING: "En cours",
  SUCCESS: "Réussie",
  FAILED: "Échouée",
  INTERRUPTED: "Interrompue",
};

export const BACKUP_USB_STATUS_LABELS: Record<BackupUsbStatus, string> = {
  NOT_APPLICABLE: "Non configurée",
  PENDING: "En attente",
  SUCCESS: "Réussie",
  FAILED: "Échouée",
};

/**
 * "YYYY-MM-DDTHH:MM:SS.sssZ" (RFC3339 UTC, as stored/returned by the
 * backend) -> "DD/MM/YYYY à HH:MM" in the *viewer's local* time zone —
 * deliberately not a bare date-only reformat (unlike
 * `child-format.ts::formatDateFr`), since a backup timestamp's exact
 * time of day is meaningful information here (rule 46's "format only
 * for display" principle still applies: the ISO string itself is
 * never stored or sent back reformatted).
 */
export function formatBackupTimestampFr(isoTimestamp: string): string {
  const date = new Date(isoTimestamp);
  if (Number.isNaN(date.getTime())) return "—";
  const datePart = new Intl.DateTimeFormat("fr-FR", { day: "2-digit", month: "2-digit", year: "numeric" }).format(date);
  const timePart = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit" }).format(date);
  return `${datePart} à ${timePart}`;
}

/** Bytes -> a human-readable French size string ("1,2 Go", "450 Mo", …). */
export function formatBytesFr(bytes: number): string {
  if (bytes < 1024) return `${bytes} o`;
  const units = ["Ko", "Mo", "Go", "To"];
  let value = bytes / 1024;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  return `${new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 1 }).format(value)} ${units[unitIndex]}`;
}

/** Whether `isoTimestamp` (an RFC3339 UTC due-date timestamp) is already in the past, relative to the viewer's own clock. */
export function isOverdue(isoTimestamp: string): boolean {
  return new Date(isoTimestamp).getTime() <= Date.now();
}
