import { z } from "zod";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_creche_settings_fields` in
 * creche_settings_service.rs) remains the authoritative validator and
 * re-checks everything on its own (rule 49). Mirrors
 * `subscription-plan-schema.ts`'s style.
 */
const NAME_MAX_LENGTH = 150;
const ADDRESS_MAX_LENGTH = 500;
const PHONE_MAX_LENGTH = 30;
const EMAIL_MAX_LENGTH = 254;
const REGISTRATION_NUMBER_MAX_LENGTH = 100;
const DIRECTOR_NAME_MAX_LENGTH = 150;
const DESCRIPTION_MAX_LENGTH = 1000;

/** Mirrors the backend's character whitelist for phone fields (see `validate_phone` in creche_settings_service.rs). */
const PHONE_CHARACTERS_PATTERN = /^[0-9+\-() ]*$/;

function isValidOptionalPhone(value: string): boolean {
  return value === "" || (PHONE_CHARACTERS_PATTERN.test(value) && /\d/.test(value));
}

export const crecheSettingsFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, "Le nom de la crèche est obligatoire.")
    .max(NAME_MAX_LENGTH, `Le nom ne peut pas dépasser ${NAME_MAX_LENGTH} caractères.`),
  address: z
    .string()
    .trim()
    .max(ADDRESS_MAX_LENGTH, `L'adresse ne peut pas dépasser ${ADDRESS_MAX_LENGTH} caractères.`)
    .optional(),
  phone: z
    .string()
    .trim()
    .max(PHONE_MAX_LENGTH, `Le téléphone ne peut pas dépasser ${PHONE_MAX_LENGTH} caractères.`)
    .refine(isValidOptionalPhone, "Le téléphone contient des caractères invalides.")
    .optional(),
  secondary_phone: z
    .string()
    .trim()
    .max(PHONE_MAX_LENGTH, `Le téléphone secondaire ne peut pas dépasser ${PHONE_MAX_LENGTH} caractères.`)
    .refine(isValidOptionalPhone, "Le téléphone secondaire contient des caractères invalides.")
    .optional(),
  email: z
    .string()
    .trim()
    .max(EMAIL_MAX_LENGTH, `L'email ne peut pas dépasser ${EMAIL_MAX_LENGTH} caractères.`)
    .optional(),
  registration_number: z
    .string()
    .trim()
    .max(
      REGISTRATION_NUMBER_MAX_LENGTH,
      `Le n° de registre ne peut pas dépasser ${REGISTRATION_NUMBER_MAX_LENGTH} caractères.`,
    )
    .optional(),
  director_name: z
    .string()
    .trim()
    .max(DIRECTOR_NAME_MAX_LENGTH, `Le nom du responsable ne peut pas dépasser ${DIRECTOR_NAME_MAX_LENGTH} caractères.`)
    .optional(),
  description: z
    .string()
    .trim()
    .max(DESCRIPTION_MAX_LENGTH, `La description ne peut pas dépasser ${DESCRIPTION_MAX_LENGTH} caractères.`)
    .optional(),
});

export type CrecheSettingsFormValues = z.infer<typeof crecheSettingsFormSchema>;

export const crecheSettingsFormDefaultValues: Partial<CrecheSettingsFormValues> = {
  name: "",
  address: "",
  phone: "",
  secondary_phone: "",
  email: "",
  registration_number: "",
  director_name: "",
  description: "",
};
