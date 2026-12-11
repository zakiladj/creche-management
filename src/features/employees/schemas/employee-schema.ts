import { z } from "zod";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_employee_fields` in employee_service.rs)
 * remains the authoritative validator and re-checks everything on its
 * own (rule 49). Mirrors `parent-schema.ts`, plus the Phase 10.1.1
 * profile/HR fields.
 */
const PHONE_MAX_LENGTH = 30;
const EMAIL_MAX_LENGTH = 254;
const ADDRESS_MAX_LENGTH = 500;
const LEVEL_MAX_LENGTH = 100;
const BARCODE_MAX_LENGTH = 100;

/** Mirrors the backend's character whitelist for phone fields (see `validate_phone` in employee_service.rs). */
const PHONE_CHARACTERS_PATTERN = /^[0-9+\-() ]*$/;

function isValidPhone(value: string): boolean {
  return PHONE_CHARACTERS_PATTERN.test(value) && /\d/.test(value);
}

export const EMPLOYEE_TYPES = ["TEACHER", "RECEPTION", "AIDE", "CLEANING", "DIRECTOR", "OTHER"] as const;
export const EMPLOYEE_STATUSES = ["ACTIVE", "INACTIVE"] as const;

/**
 * No email-format check is applied here, on purpose — same reasoning as
 * `parent-schema.ts`: no such pattern exists anywhere in this codebase
 * to reuse, so the frontend does not invent a stricter rule the backend
 * doesn't share. `salary` stays a plain string field here (like every
 * other input in this form) rather than fighting React Hook Form's
 * `valueAsNumber` typing — `toEmployeeMutationInput` converts it to a
 * number for the backend.
 */
export const employeeFormSchema = z.object({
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
    .refine((value) => value === "" || isValidPhone(value), "Le numéro de téléphone contient des caractères invalides.")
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
  employee_type: z.enum(EMPLOYEE_TYPES, {
    error: "Veuillez sélectionner un type d'employé.",
  }),
  status: z.enum(EMPLOYEE_STATUSES, {
    error: "Veuillez sélectionner un statut.",
  }),
  level: z
    .string()
    .trim()
    .max(LEVEL_MAX_LENGTH, `Le niveau ne peut pas dépasser ${LEVEL_MAX_LENGTH} caractères.`)
    .optional(),
  salary: z
    .string()
    .trim()
    .refine((value) => value === "" || (!Number.isNaN(Number(value)) && Number(value) >= 0), {
      message: "Le salaire doit être un nombre positif.",
    })
    .optional(),
  hire_date: z.string().trim().optional(),
  barcode_code: z
    .string()
    .trim()
    .max(BARCODE_MAX_LENGTH, `Le code-barres ne peut pas dépasser ${BARCODE_MAX_LENGTH} caractères.`)
    .optional(),
});

export type EmployeeFormValues = z.infer<typeof employeeFormSchema>;

export const employeeFormDefaultValues: Partial<EmployeeFormValues> = {
  first_name: "",
  last_name: "",
  phone: "",
  secondary_phone: "",
  email: "",
  address: "",
  status: "ACTIVE",
  level: "",
  salary: "",
  hire_date: "",
  barcode_code: "",
};
