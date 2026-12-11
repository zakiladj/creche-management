import type { CashMovementType, CashSessionStatus, ManualCashMovementType } from "../types/cash";
import type { FinanceApiError } from "../types/finance";

export const CASH_SESSION_STATUS_LABELS: Record<CashSessionStatus, string> = {
  OPEN: "Ouverte",
  CLOSED: "Fermée",
};

export const CASH_MOVEMENT_TYPE_LABELS: Record<CashMovementType, string> = {
  PAYMENT_CASH_IN: "Paiement espèces",
  EXPENSE_CASH_OUT: "Charge espèces",
  MANUAL_CASH_IN: "Entrée manuelle",
  MANUAL_CASH_OUT: "Sortie manuelle",
  DEPOSIT: "Versement",
  WITHDRAWAL: "Retrait",
  ADJUSTMENT_IN: "Ajustement (+)",
  ADJUSTMENT_OUT: "Ajustement (−)",
};

export const MANUAL_MOVEMENT_TYPES: ManualCashMovementType[] = ["MANUAL_CASH_IN", "MANUAL_CASH_OUT", "DEPOSIT", "WITHDRAWAL", "ADJUSTMENT_IN", "ADJUSTMENT_OUT"];

/** RFC3339 UTC ("2026-10-17T09:30:00.000Z") -> "17/10/2026 10:30" in the machine's local time (display only). */
export function formatDateTimeFr(timestamp: string): string {
  const date = new Date(timestamp);
  if (Number.isNaN(date.getTime())) return timestamp;
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${pad(date.getDate())}/${pad(date.getMonth() + 1)}/${date.getFullYear()} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** "Caisse équilibrée" / "Excédent" / "Manque" for a closing difference. */
export function describeDifference(difference: number): string {
  if (difference === 0) return "Caisse équilibrée";
  return difference > 0 ? "Excédent" : "Manque";
}

/** Signed French rendering for a difference, e.g. "+40,50 DA" / "−40,00 DA". */
export function formatSignedPriceFr(amount: number): string {
  const formatted = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(Math.abs(amount));
  const sign = amount > 0 ? "+" : amount < 0 ? "−" : "";
  return `${sign}${formatted} DA`;
}

/**
 * Backend messages are English (CLAUDE.md rule 5); known ones are
 * translated here, once. Anything unrecognised becomes a generic French
 * sentence — a raw backend or SQLite string is never shown.
 */
const KNOWN_MESSAGES: Array<[string, string]> = [
  ["already open", "Une caisse est déjà ouverte."],
  ["no cash session is currently open", "Aucune caisse n'est actuellement ouverte."],
  ["already closed", "Cette caisse est déjà clôturée."],
  ["closed cash session", "Impossible de modifier une caisse fermée."],
  ["opening amount must not be negative", "Le fond de caisse ne peut pas être négatif."],
  ["counted amount must not be negative", "Le solde réel compté ne peut pas être négatif."],
  ["amount must be greater than zero", "Le montant doit être supérieur à zéro."],
  ["amount is too large", "Le montant saisi est trop élevé."],
  ["reason is required", "Le motif est obligatoire."],
  ["already cancelled", "Ce mouvement est déjà annulé."],
  ["automatic movement", "Un mouvement automatique suit sa transaction d'origine et ne peut pas être annulé ici."],
  ["automatic movements cannot be created", "Ce type de mouvement ne peut pas être créé manuellement."],
  ["must be at most", "Un champ dépasse la longueur maximale autorisée."],
  ["date_from must not be after", "La date de début doit précéder la date de fin."],
  ["not found", "Élément introuvable."],
];

export function toCashErrorMessage(error: unknown, fallback = "Opération impossible pour le moment."): string {
  const apiError = error as Partial<FinanceApiError> | undefined;
  if (apiError?.kind === "Forbidden") {
    return "Vous n'avez pas l'autorisation d'effectuer cette action.";
  }
  if (apiError?.kind === "Validation" || apiError?.kind === "NotFound") {
    const message = apiError.message ?? "";
    const match = KNOWN_MESSAGES.find(([needle]) => message.includes(needle));
    if (match) return match[1];
  }
  return fallback;
}
