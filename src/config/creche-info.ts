/**
 * Official crèche identity used on generated documents (attestations, the
 * child card, and future printable exports). Centralized here so it is
 * never retyped/duplicated across components — update it in one place.
 */
export const CRECHE_INFO = {
  name: "Crèche Ali Wa Meriem",
  addressLine: "11 Rue Djouhel Boumedien, 1er / 2ème étage, Sidi Bel Abbes",
  city: "Sidi Bel Abbes",
  phones: ["0658718913", "0659841210"],
  email: "aliwameriem@gmail.com",
} as const;

/**
 * The school year shown on documents (attestation, child card). There is
 * no Settings module yet to own this value, so it lives here as a single
 * centralized constant instead of being scattered across components —
 * replace this with a real Settings-backed value once that module exists.
 */
export const CURRENT_SCHOOL_YEAR = "2026-2027";
