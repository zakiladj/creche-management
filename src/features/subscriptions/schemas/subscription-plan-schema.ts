import { z } from "zod";

/**
 * Frontend validation only — a fast, French-language first check so the
 * user isn't stuck round-tripping to the backend for obvious mistakes.
 * The backend (`validate_subscription_plan_fields` in
 * subscription_plan_service.rs) remains the authoritative validator and
 * re-checks everything on its own (rule 49). Mirrors `class-schema.ts`.
 */
const TITLE_MAX_LENGTH = 150;
const DESCRIPTION_MAX_LENGTH = 1000;
const MIN_DURATION_DAYS = 1;
const MAX_DURATION_DAYS = 3650;

export const subscriptionPlanFormSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, "Le titre de l'abonnement est obligatoire.")
    .max(TITLE_MAX_LENGTH, `Le titre ne peut pas dépasser ${TITLE_MAX_LENGTH} caractères.`),
  subscription_type: z.enum(["MONTHLY", "QUARTERLY", "BIANNUAL", "ANNUAL", "OTHER"], {
    error: "Veuillez sélectionner le type d'abonnement.",
  }),
  duration_days: z
    .string()
    .trim()
    .min(1, "La durée en jours est obligatoire.")
    .refine((value) => Number.isInteger(Number(value)), "La durée doit être un nombre entier de jours.")
    .refine((value) => Number(value) >= MIN_DURATION_DAYS, `La durée doit être au moins ${MIN_DURATION_DAYS} jour.`)
    .refine((value) => Number(value) <= MAX_DURATION_DAYS, `La durée ne peut pas dépasser ${MAX_DURATION_DAYS} jours.`),
  price: z
    .string()
    .trim()
    .min(1, "Le prix est obligatoire.")
    .refine((value) => !Number.isNaN(Number(value)), "Le prix doit être un nombre.")
    .refine((value) => Number(value) >= 0, "Le prix ne peut pas être négatif."),
  registration_fee: z
    .string()
    .trim()
    .refine((value) => value === "" || !Number.isNaN(Number(value)), "Les frais d'inscription doivent être un nombre.")
    .refine((value) => value === "" || Number(value) >= 0, "Les frais d'inscription ne peuvent pas être négatifs.")
    .optional(),
  books_fee: z
    .string()
    .trim()
    .refine((value) => value === "" || !Number.isNaN(Number(value)), "Les frais de livres doivent être un nombre.")
    .refine((value) => value === "" || Number(value) >= 0, "Les frais de livres ne peuvent pas être négatifs.")
    .optional(),
  description: z
    .string()
    .trim()
    .max(DESCRIPTION_MAX_LENGTH, `La description ne peut pas dépasser ${DESCRIPTION_MAX_LENGTH} caractères.`)
    .optional(),
  status: z.enum(["ACTIVE", "INACTIVE"], {
    error: "Veuillez sélectionner un statut.",
  }),
  day_type: z.enum(["HALF_DAY", "FULL_DAY"], {
    error: "Veuillez sélectionner le type de journée.",
  }),
});

export type SubscriptionPlanFormValues = z.infer<typeof subscriptionPlanFormSchema>;

/**
 * Deliberately a `Partial`, not a full `SubscriptionPlanFormValues`:
 * `subscription_type` is left `undefined` so the Select opens
 * unselected (showing its placeholder) rather than pre-choosing
 * "Mensuel" for the user — same reasoning as `ChildForm`'s `gender`.
 */
export const subscriptionPlanFormDefaultValues: Partial<SubscriptionPlanFormValues> = {
  title: "",
  duration_days: "",
  price: "",
  registration_fee: "",
  books_fee: "",
  description: "",
  status: "ACTIVE",
};
