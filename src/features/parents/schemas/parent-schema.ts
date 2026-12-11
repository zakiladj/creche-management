import { z } from "zod";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_parent_fields` in parent_service.rs) remains the
 * authoritative validator and re-checks everything on its own (rule 49).
 */
const PHONE_MAX_LENGTH = 30;
const EMAIL_MAX_LENGTH = 254;
const ADDRESS_MAX_LENGTH = 500;
const PROFESSION_MAX_LENGTH = 200;

/** Mirrors the backend's character whitelist for phone fields (see `validate_phone` in parent_service.rs). */
const PHONE_CHARACTERS_PATTERN = /^[0-9+\-() ]*$/;

function isValidPhone(value: string): boolean {
  return PHONE_CHARACTERS_PATTERN.test(value) && /\d/.test(value);
}

/**
 * No email-format check is applied here, on purpose: `parent_service.rs`
 * itself has no email-format validation (deliberately — no such pattern
 * exists anywhere in this codebase to reuse, per Step 9.4.1), so the
 * frontend does not invent a stricter rule the backend doesn't share.
 */
export const parentFormSchema = z.object({
  first_name: z.string().trim().min(1, "Le prénom est obligatoire."),
  last_name: z.string().trim().min(1, "Le nom est obligatoire."),
  phone: z
    .string()
    .trim()
    .min(1, "Le téléphone est obligatoire.")
    .max(PHONE_MAX_LENGTH, `Le téléphone ne peut pas dépasser ${PHONE_MAX_LENGTH} caractères.`)
    .refine(isValidPhone, "Le numéro de téléphone contient des caractères invalides."),
  secondary_phone: z
    .string()
    .trim()
    .max(PHONE_MAX_LENGTH, `Le téléphone ne peut pas dépasser ${PHONE_MAX_LENGTH} caractères.`)
    .refine(
      (value) => value === "" || isValidPhone(value),
      "Le numéro de téléphone contient des caractères invalides.",
    )
    .optional(),
  email: z
    .string()
    .trim()
    .max(EMAIL_MAX_LENGTH, `L'email ne peut pas dépasser ${EMAIL_MAX_LENGTH} caractères.`)
    .optional(),
  address: z
    .string()
    .trim()
    .max(ADDRESS_MAX_LENGTH, `L'adresse ne peut pas dépasser ${ADDRESS_MAX_LENGTH} caractères.`)
    .optional(),
  profession: z
    .string()
    .trim()
    .max(PROFESSION_MAX_LENGTH, `La profession ne peut pas dépasser ${PROFESSION_MAX_LENGTH} caractères.`)
    .optional(),
});

export type ParentFormValues = z.infer<typeof parentFormSchema>;

export const parentFormDefaultValues: Partial<ParentFormValues> = {
  first_name: "",
  last_name: "",
  phone: "",
  secondary_phone: "",
  email: "",
  address: "",
  profession: "",
};
