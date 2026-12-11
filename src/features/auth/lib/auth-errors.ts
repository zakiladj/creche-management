import type { AuthApiError } from "../types/auth";

/**
 * Extracts a clean, French, user-safe message from a Tauri command
 * rejection — same convention every feature's own `toErrorMessage`
 * follows. `login`/`create_first_admin` already return a safe,
 * generic message for invalid credentials (never revealing which
 * half was wrong), so this never needs special-casing by `kind`.
 */
export function toAuthErrorMessage(error: unknown): string {
  const apiError = error as Partial<AuthApiError> | undefined;
  if (apiError && typeof apiError.message === "string") {
    return apiError.message;
  }
  return "Une erreur inattendue est survenue.";
}

/** `true` for the one error kind that means "the session is gone — return to Login," never shown as an inline form error. */
export function isUnauthenticatedError(error: unknown): boolean {
  const apiError = error as Partial<AuthApiError> | undefined;
  return apiError?.kind === "Unauthenticated";
}
