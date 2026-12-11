import type { NotificationApiError, NotificationSeverity, NotificationType } from "../types/notification";

/** Visible French labels for `NotificationType` — internal values stay English (rule 45/52). */
export const NOTIFICATION_TYPE_LABELS: Record<NotificationType, string> = {
  SUBSCRIPTION: "Abonnement",
  PAYMENT: "Paiement",
  ATTENDANCE: "Présence",
  PLANNING: "Planning",
  SYSTEM: "Système",
};

/** Visible French labels for `NotificationSeverity` — this phase's own spec names these exact three. */
export const NOTIFICATION_SEVERITY_LABELS: Record<NotificationSeverity, string> = {
  INFO: "Information",
  WARNING: "Attention",
  CRITICAL: "Critique",
};

/**
 * Formats an RFC3339 UTC timestamp (`created_at`) as a short French
 * relative time ("à l'instant" / "il y a 5 min" / "il y a 3 h" / "il y
 * a 2 j"), falling back to a plain `DD/MM/YYYY HH:MM` for anything
 * older than a week — this project's first "relative time" helper (no
 * prior precedent existed; confirmed by inspection before writing
 * this). Computed from the browser's own clock at render time, never
 * stored or sent back to the backend.
 */
export function formatRelativeTimeFr(rfc3339: string): string {
  const then = new Date(rfc3339).getTime();
  if (Number.isNaN(then)) return "—";

  const diffMs = Date.now() - then;
  const diffMinutes = Math.floor(diffMs / 60_000);

  if (diffMinutes < 1) return "à l'instant";
  if (diffMinutes < 60) return `il y a ${diffMinutes} min`;

  const diffHours = Math.floor(diffMinutes / 60);
  if (diffHours < 24) return `il y a ${diffHours} h`;

  const diffDays = Math.floor(diffHours / 24);
  if (diffDays < 7) return `il y a ${diffDays} j`;

  return formatDateTimeFr(rfc3339);
}

/** RFC3339 UTC timestamp -> "DD/MM/YYYY HH:MM" (local time, French display only). */
export function formatDateTimeFr(rfc3339: string): string {
  const date = new Date(rfc3339);
  if (Number.isNaN(date.getTime())) return "—";

  const day = String(date.getDate()).padStart(2, "0");
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const year = date.getFullYear();
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${day}/${month}/${year} ${hours}:${minutes}`;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<NotificationApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

export { toErrorMessage as toNotificationErrorMessage };
