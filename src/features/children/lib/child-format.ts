import type { ChildStatus, Gender } from "../types/child";

/** Business enum values stay English internally; only these labels are French. */
export const STATUS_LABELS: Record<ChildStatus, string> = {
  ACTIVE: "Actif",
  INACTIVE: "Inactif",
  ARCHIVED: "Archivé",
};

/** Not used as a table column yet — kept ready for future forms/detail pages. */
export const GENDER_LABELS: Record<Gender, string> = {
  MALE: "Masculin",
  FEMALE: "Féminin",
};

/** "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" (French display only). */
export function formatDateFr(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/**
 * Age is never stored in the database — it is derived from `date_of_birth`
 * on every render instead.
 */
export function calculateAgeInYears(isoDateOfBirth: string): number {
  const [year, month, day] = isoDateOfBirth.split("-").map(Number);
  const birthDate = new Date(year, month - 1, day);
  const today = new Date();

  let age = today.getFullYear() - birthDate.getFullYear();
  const hasHadBirthdayThisYear =
    today.getMonth() > birthDate.getMonth() ||
    (today.getMonth() === birthDate.getMonth() &&
      today.getDate() >= birthDate.getDate());

  if (!hasHadBirthdayThisYear) {
    age -= 1;
  }

  return Math.max(age, 0);
}

export function formatAgeFr(isoDateOfBirth: string): string {
  const age = calculateAgeInYears(isoDateOfBirth);
  return `${age} an${age > 1 ? "s" : ""}`;
}

/**
 * Today's date as "YYYY-MM-DD" in the *local* timezone. Deliberately built
 * from `getFullYear`/`getMonth`/`getDate` rather than
 * `toISOString().slice(0, 10)`, which reads UTC and can report tomorrow's
 * (or yesterday's) date near midnight depending on the user's timezone.
 */
export function todayIsoDate(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}
