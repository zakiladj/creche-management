import { describe, expect, it } from "vitest";

import { expenseFormSchema, parseAmountInput } from "../schemas/expense-schema";
import { toExpenseErrorMessage } from "./expense-format";

describe("toExpenseErrorMessage", () => {
  it("translates known backend validation messages to French", () => {
    expect(toExpenseErrorMessage({ kind: "Validation", message: "amount must be greater than zero" })).toBe("Le montant doit être supérieur à zéro.");
    expect(toExpenseErrorMessage({ kind: "Validation", message: "the selected category is inactive" })).toBe("La catégorie sélectionnée est inactive.");
    expect(toExpenseErrorMessage({ kind: "Validation", message: "the invoice is no longer available" })).toBe("La facture n'est plus disponible.");
    expect(toExpenseErrorMessage({ kind: "Validation", message: "an expense category with this name already exists" })).toBe(
      "Une catégorie de charge portant ce nom existe déjà.",
    );
  });

  it("never leaks a raw or unknown backend/SQLite message", () => {
    const message = toExpenseErrorMessage({ kind: "Database", message: "UNIQUE constraint failed: financial_categories.name" });
    expect(message).toBe("Impossible d'enregistrer la charge.");
    expect(message).not.toMatch(/UNIQUE|constraint|financial_/);
  });

  it("reports a permission failure clearly", () => {
    expect(toExpenseErrorMessage({ kind: "Forbidden", message: "forbidden" })).toBe("Vous n'avez pas l'autorisation d'effectuer cette action.");
  });
});

describe("expense form schema", () => {
  const valid = { expense_date: "2026-03-01", category_id: "6", label: "Loyer", amount: "35 000,50" };

  it("accepts a French-formatted amount and converts it exactly", () => {
    expect(expenseFormSchema.safeParse(valid).success).toBe(true);
    expect(parseAmountInput("35 000,50")).toBe(35000.5);
  });

  it("rejects zero, negative and non-numeric amounts with the French message", () => {
    for (const amount of ["0", "-5", "abc", ""]) {
      const result = expenseFormSchema.safeParse({ ...valid, amount });
      expect(result.success).toBe(false);
    }
    const zero = expenseFormSchema.safeParse({ ...valid, amount: "0" });
    expect(!zero.success && zero.error.issues[0].message).toBe("Le montant doit être supérieur à zéro.");
  });

  it("requires a label and a category", () => {
    expect(expenseFormSchema.safeParse({ ...valid, label: "  " }).success).toBe(false);
    expect(expenseFormSchema.safeParse({ ...valid, category_id: "" }).success).toBe(false);
  });
});
