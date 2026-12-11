import type { AuditAction, AuditApiError, AuditModule } from "../types/audit";

/** Visible French labels for `AuditAction` — internal values stay English (rule 45/52). */
export const AUDIT_ACTION_LABELS: Record<AuditAction, string> = {
  CREATE: "Création",
  UPDATE: "Modification",
  DELETE: "Suppression",
  ACTIVATE: "Activation",
  DEACTIVATE: "Désactivation",
  PAYMENT_REGISTERED: "Paiement enregistré",
  SUBSCRIPTION_CREATED: "Abonnement créé",
  SUBSCRIPTION_RENEWED: "Abonnement renouvelé",
  SUBSCRIPTION_UPDATED: "Abonnement modifié",
  ATTENDANCE_CREATED: "Présence enregistrée",
  ATTENDANCE_UPDATED: "Présence modifiée",
  ATTENDANCE_CHECK_IN: "Entrée (scan)",
  ATTENDANCE_CHECK_OUT: "Sortie (scan)",
  PLANNING_CREATED: "Activité planifiée",
  PLANNING_UPDATED: "Planning modifié",
  PLANNING_DELETED: "Planning supprimé",
  USER_CREATED: "Utilisateur créé",
  USER_UPDATED: "Utilisateur modifié",
  USER_ACTIVATED: "Compte activé",
  USER_DEACTIVATED: "Compte désactivé",
  PERMISSIONS_UPDATED: "Permissions modifiées",
  PASSWORD_RESET: "Mot de passe réinitialisé",
  SETTINGS_UPDATED: "Paramètres modifiés",
};

/** Visible French labels for `AuditModule` — a different, smaller set than the permission matrix's own module labels. */
export const AUDIT_MODULE_LABELS: Record<AuditModule, string> = {
  CHILDREN: "Enfants",
  PARENTS: "Parents",
  EMPLOYEES: "Employés",
  CLASSES: "Classes",
  SUBSCRIPTIONS: "Abonnements",
  ATTENDANCE: "Présences",
  FINANCE: "Finance",
  PLANNING: "Planning",
  USERS: "Utilisateurs",
  SETTINGS: "Paramètres",
};

export const ALL_AUDIT_MODULES: AuditModule[] = ["CHILDREN", "PARENTS", "EMPLOYEES", "CLASSES", "SUBSCRIPTIONS", "ATTENDANCE", "FINANCE", "PLANNING", "USERS", "SETTINGS"];

export const ALL_AUDIT_ACTIONS: AuditAction[] = [
  "CREATE",
  "UPDATE",
  "DELETE",
  "ACTIVATE",
  "DEACTIVATE",
  "PAYMENT_REGISTERED",
  "SUBSCRIPTION_CREATED",
  "SUBSCRIPTION_RENEWED",
  "SUBSCRIPTION_UPDATED",
  "ATTENDANCE_CREATED",
  "ATTENDANCE_UPDATED",
  "ATTENDANCE_CHECK_IN",
  "ATTENDANCE_CHECK_OUT",
  "PLANNING_CREATED",
  "PLANNING_UPDATED",
  "PLANNING_DELETED",
  "USER_CREATED",
  "USER_UPDATED",
  "USER_ACTIVATED",
  "USER_DEACTIVATED",
  "PERMISSIONS_UPDATED",
  "PASSWORD_RESET",
  "SETTINGS_UPDATED",
];

/** RFC3339 UTC timestamp -> "DD/MM/YYYY HH:MM" (local time, display only) — same convention `notification-format.ts::formatDateTimeFr` already established. */
export function formatAuditDateTimeFr(rfc3339: string): string {
  const date = new Date(rfc3339);
  if (Number.isNaN(date.getTime())) return "—";

  const day = String(date.getDate()).padStart(2, "0");
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const year = date.getFullYear();
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${day}/${month}/${year} ${hours}:${minutes}`;
}

export function toAuditErrorMessage(error: unknown): string {
  const apiError = error as Partial<AuditApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}
