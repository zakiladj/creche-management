import { z } from "zod";

import { todayIsoDate } from "../lib/child-format";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_common_fields` in child_service.rs) remains the
 * authoritative validator and re-checks everything on its own.
 */
const NOTES_MAX_LENGTH = 2000;
const PHONE_MAX_LENGTH = 30;
const ALLERGIES_MAX_LENGTH = 1000;
const MEDICAL_NOTES_MAX_LENGTH = 2000;

/** Mirrors the backend's character whitelist for `primary_phone` (see `validate_phone` in child_service.rs). */
const PHONE_CHARACTERS_PATTERN = /^[0-9+\-() ]*$/;

function isNotFutureIsoDate(value: string): boolean {
  return value <= todayIsoDate();
}

export const childFormSchema = z.object({
  first_name: z
    .string()
    .trim()
    .min(1, "Le prénom est obligatoire."),
  last_name: z
    .string()
    .trim()
    .min(1, "Le nom est obligatoire."),
  date_of_birth: z
    .string()
    .min(1, "La date de naissance est obligatoire.")
    .refine(isNotFutureIsoDate, "La date de naissance ne peut pas être dans le futur."),
  gender: z.enum(["MALE", "FEMALE"], {
    error: "Veuillez sélectionner le sexe.",
  }),
  place_of_birth: z.string().trim().optional(),
  enrollment_date: z.string().min(1, "La date d'inscription est obligatoire."),
  group_name: z.string().trim().optional(),
  status: z.enum(["ACTIVE", "INACTIVE"], {
    error: "Veuillez sélectionner un statut.",
  }),
  /**
   * Holds the selected class's id as a string, or the sentinel `"NONE"`
   * for "no class" — a real, explicitly selectable option in the
   * `Select` (not just an empty/placeholder state), so an edit can
   * clear a class assignment back to none. The backend's `class_id:
   * Option<i64>` is the authority on whether the class has room (rule
   * 49) — this field only carries the choice; `"NONE"` is never sent to
   * the backend (see `toChildMutationInput`).
   */
  class_id: z.string().optional(),
  notes: z
    .string()
    .trim()
    .max(NOTES_MAX_LENGTH, `Les notes ne peuvent pas dépasser ${NOTES_MAX_LENGTH} caractères.`)
    .optional(),
  primary_phone: z
    .string()
    .trim()
    .max(PHONE_MAX_LENGTH, `Le numéro de téléphone ne peut pas dépasser ${PHONE_MAX_LENGTH} caractères.`)
    .refine(
      (value) => value === "" || PHONE_CHARACTERS_PATTERN.test(value),
      "Le numéro de téléphone contient des caractères invalides.",
    )
    .refine(
      (value) => value === "" || /\d/.test(value),
      "Le numéro de téléphone doit contenir au moins un chiffre.",
    )
    .optional(),
  allergies: z
    .string()
    .trim()
    .max(ALLERGIES_MAX_LENGTH, `Les allergies ne peuvent pas dépasser ${ALLERGIES_MAX_LENGTH} caractères.`)
    .optional(),
  medical_notes: z
    .string()
    .trim()
    .max(
      MEDICAL_NOTES_MAX_LENGTH,
      `Les notes médicales ne peuvent pas dépasser ${MEDICAL_NOTES_MAX_LENGTH} caractères.`,
    )
    .optional(),
});

export type ChildFormValues = z.infer<typeof childFormSchema>;

/**
 * Deliberately a `Partial`, not a full `ChildFormValues`: `gender` is left
 * `undefined` so the Select opens unselected (showing its placeholder)
 * rather than pre-choosing "Masculin"/"Féminin" for the user. React Hook
 * Form accepts a deep-partial `defaultValues` object.
 */
export const childFormDefaultValues: Partial<ChildFormValues> = {
  first_name: "",
  last_name: "",
  date_of_birth: "",
  place_of_birth: "",
  enrollment_date: todayIsoDate(),
  group_name: "",
  status: "ACTIVE",
  class_id: "NONE",
  notes: "",
  primary_phone: "",
  allergies: "",
  medical_notes: "",
};
