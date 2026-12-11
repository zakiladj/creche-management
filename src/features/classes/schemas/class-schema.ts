import { z } from "zod";

import { CURRENT_SCHOOL_YEAR } from "@/config/creche-info";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_class_fields`/`validate_teacher` in
 * class_service.rs) remains the authoritative validator and re-checks
 * everything on its own (rule 49), including the one rule this schema
 * *cannot* check client-side: whether the picked `teacher_id` is
 * currently an active teacher (that requires a database read).
 * Mirrors `employee-schema.ts`.
 */
const NAME_MAX_LENGTH = 100;
const LEVEL_MAX_LENGTH = 100;
const DESCRIPTION_MAX_LENGTH = 1000;
const SCHOOL_YEAR_MAX_LENGTH = 20;
const MIN_CAPACITY = 1;
const MAX_CAPACITY = 200;

export const classFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, "Le nom de la classe est obligatoire.")
    .max(NAME_MAX_LENGTH, `Le nom ne peut pas dépasser ${NAME_MAX_LENGTH} caractères.`),
  level: z
    .string()
    .trim()
    .min(1, "Le niveau est obligatoire.")
    .max(LEVEL_MAX_LENGTH, `Le niveau ne peut pas dépasser ${LEVEL_MAX_LENGTH} caractères.`),
  capacity: z
    .string()
    .trim()
    .min(1, "La capacité est obligatoire.")
    .refine((value) => Number.isInteger(Number(value)), "La capacité doit être un nombre entier.")
    .refine((value) => Number(value) >= MIN_CAPACITY, `La capacité doit être au moins ${MIN_CAPACITY}.`)
    .refine((value) => Number(value) <= MAX_CAPACITY, `La capacité ne peut pas dépasser ${MAX_CAPACITY}.`),
  teacher_id: z.string().trim().min(1, "Veuillez sélectionner l'enseignant(e) responsable."),
  description: z
    .string()
    .trim()
    .max(DESCRIPTION_MAX_LENGTH, `La description ne peut pas dépasser ${DESCRIPTION_MAX_LENGTH} caractères.`)
    .optional(),
  school_year: z
    .string()
    .trim()
    .min(1, "L'année scolaire est obligatoire.")
    .max(SCHOOL_YEAR_MAX_LENGTH, `L'année scolaire ne peut pas dépasser ${SCHOOL_YEAR_MAX_LENGTH} caractères.`),
});

export type ClassFormValues = z.infer<typeof classFormSchema>;

/**
 * `school_year` defaults to the centralized `CURRENT_SCHOOL_YEAR`
 * (`src/config/creche-info.ts`, rule 76 — never retyped inline) rather
 * than an empty string, so a new class starts pointing at the current
 * year without the user having to type it every time.
 */
export const classFormDefaultValues: Partial<ClassFormValues> = {
  name: "",
  level: "",
  capacity: "",
  teacher_id: "",
  description: "",
  school_year: CURRENT_SCHOOL_YEAR,
};
