import { describe, expect, it } from "vitest";

import { describeDifference, formatSignedPriceFr, toCashErrorMessage } from "./cash-format";

describe("cash difference formatting", () => {
  it("labels a balanced, surplus and shortage difference", () => {
    expect(describeDifference(0)).toBe("Caisse équilibrée");
    expect(describeDifference(40.5)).toBe("Excédent");
    expect(describeDifference(-40)).toBe("Manque");
  });

  it("keeps the sign visible and never clamps a negative difference to zero", () => {
    expect(formatSignedPriceFr(0)).toMatch(/^0,00\sDA$/);
    expect(formatSignedPriceFr(40.5)).toMatch(/^\+40,50\sDA$/);
    expect(formatSignedPriceFr(-40)).toMatch(/^−40,00\sDA$/);
  });
});

describe("toCashErrorMessage", () => {
  it("translates the known backend messages to French", () => {
    expect(toCashErrorMessage({ kind: "Validation", message: "a cash session is already open" })).toBe("Une caisse est déjà ouverte.");
    expect(toCashErrorMessage({ kind: "Validation", message: "no cash session is currently open" })).toBe("Aucune caisse n'est actuellement ouverte.");
    expect(toCashErrorMessage({ kind: "Validation", message: "this cash session is already closed" })).toBe("Cette caisse est déjà clôturée.");
    expect(toCashErrorMessage({ kind: "Validation", message: "a movement of a closed cash session cannot be modified" })).toBe("Impossible de modifier une caisse fermée.");
    expect(toCashErrorMessage({ kind: "Validation", message: "amount must be greater than zero" })).toBe("Le montant doit être supérieur à zéro.");
  });

  it("never leaks a raw SQLite or unknown message", () => {
    const message = toCashErrorMessage({ kind: "Database", message: "constraint failed: cash_sessions.status" });
    expect(message).toBe("Opération impossible pour le moment.");
    expect(message).not.toMatch(/constraint|cash_sessions/);
  });

  it("reports a permission failure clearly", () => {
    expect(toCashErrorMessage({ kind: "Forbidden", message: "forbidden" })).toBe("Vous n'avez pas l'autorisation d'effectuer cette action.");
  });
});
