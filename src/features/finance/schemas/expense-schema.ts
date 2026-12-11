import { z } from "zod";

/**
 * Frontend validation only — a fast French first check. The backend
 * (`expense_service::validate_fields`) stays the authority and
 * re-checks everything (rule 49). `amount` is kept as the user's text
 * and converted at submit time, so an invalid string is never silently
 * coerced to a number.
 */
export function parseAmountInput(raw: string): number {
  return Number(raw.trim().replace(/\s/g, "").replace(",", "."));
}

export const expenseFormSchema = z.object({
  expense_date: z.string().min(1, "La date est obligatoire."),
  category_id: z.string().min(1, "Veuillez sélectionner une catégorie."),
  label: z.string().trim().min(1, "Le libellé est obligatoire.").max(200, "200 caractères maximum."),
  amount: z
    .string()
    .trim()
    .min(1, "Le montant est obligatoire.")
    .refine((value) => {
      const parsed = parseAmountInput(value);
      return Number.isFinite(parsed) && parsed > 0;
    }, "Le montant doit être supérieur à zéro."),
  supplier: z.string().trim().max(150, "150 caractères maximum.").optional(),
  invoice_number: z.string().trim().max(80, "80 caractères maximum.").optional(),
  notes: z.string().trim().max(1000, "1000 caractères maximum.").optional(),
  /** `""` = non précisé. */
  payment_method: z.string().optional(),
});

export type ExpenseFormValues = z.infer<typeof expenseFormSchema>;
