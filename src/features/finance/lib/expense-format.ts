import type { ExpenseStatus } from "../types/expense";
import type { FinanceApiError } from "../types/finance";

/** Visible enum labels are French; internal enum values stay English (rules 45/52). */
export const EXPENSE_STATUS_LABELS: Record<ExpenseStatus, string> = {
  ACTIVE: "Active",
  CANCELLED: "Annulée",
};

/**
 * Backend `AppError::Validation` messages are English (CLAUDE.md rule
 * 5), but this module's users must read French. Known messages are
 * translated here, once; anything unrecognised falls back to a generic
 * French sentence — a raw backend/SQLite string is never shown.
 */
const KNOWN_MESSAGES: Array<[string, string]> = [
  ["amount must be greater than zero", "Le montant doit être supérieur à zéro."],
  ["amount is too large", "Le montant saisi est trop élevé."],
  ["label is required", "Le libellé est obligatoire."],
  ["name is required", "Le nom est obligatoire."],
  ["the selected category is inactive", "La catégorie sélectionnée est inactive."],
  ["expense_date must be a valid", "La date saisie n'est pas valide."],
  ["date_from must not be after", "La date de début doit précéder la date de fin."],
  ["already exists", "Une catégorie de charge portant ce nom existe déjà."],
  ["a cancelled expense", "Une charge annulée ne peut plus être modifiée."],
  ["unsupported file format", "Format non pris en charge : PDF, JPG ou PNG uniquement."],
  ["not a valid PDF, JPG or PNG", "Le fichier sélectionné n'est pas un PDF, JPG ou PNG valide."],
  ["maximum size", "Le fichier dépasse la taille maximale de 10 Mo."],
  ["could not be found", "Le fichier sélectionné est introuvable."],
  ["could not be read", "Le fichier sélectionné est illisible."],
  ["no longer available", "La facture n'est plus disponible."],
  ["no invoice attached", "Aucune facture n'est jointe à cette charge."],
  ["at most", "Un champ dépasse la longueur maximale autorisée."],
  ["category", "La catégorie sélectionnée est introuvable ou invalide."],
];

export function toExpenseErrorMessage(error: unknown, fallback = "Impossible d'enregistrer la charge."): string {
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
