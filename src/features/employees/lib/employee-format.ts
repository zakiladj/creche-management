import type { EmployeeStatus, EmployeeType } from "../types/employee";

/**
 * Visible enum labels are French; internal enum values stay English
 * (rule 45/52) — exactly the `Record<EnumType, string>` pattern already
 * used for `STATUS_LABELS`/`GENDER_LABELS` in the Children feature and
 * expected by every `Select`'s `Value` in this app (Base UI's
 * `Select.Value` shows the raw value by default, not a matched item's
 * label).
 */
export const EMPLOYEE_TYPE_LABELS: Record<EmployeeType, string> = {
  TEACHER: "Enseignant(e)",
  RECEPTION: "Réceptionniste",
  AIDE: "Aide",
  CLEANING: "Femme de ménage",
  DIRECTOR: "Directeur/Directrice",
  OTHER: "Autre",
};

/** Same French-label convention as `EMPLOYEE_TYPE_LABELS` (rule 45/52). */
export const EMPLOYEE_STATUS_LABELS: Record<EmployeeStatus, string> = {
  ACTIVE: "Actif",
  INACTIVE: "Inactif",
};

/**
 * "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only).
 * Duplicated from `child-format.ts::formatDateFr` (Children feature is
 * off-limits to import from) — same deliberate tradeoff as
 * `use-debounced-value.ts`.
 */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** French thousands-grouped number formatting — no currency symbol assumed, since this project has no established currency convention yet (no Payments module exists). */
export function formatSalaryFr(salary: number): string {
  return new Intl.NumberFormat("fr-FR").format(salary);
}
